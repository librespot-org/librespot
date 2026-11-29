use std::io;

use symphonia::core::{
    audio::SampleBuffer,
    codecs::{
        CODEC_TYPE_AAC, CODEC_TYPE_MP1, CODEC_TYPE_MP2, CODEC_TYPE_MP3, CODEC_TYPE_OPUS,
        CODEC_TYPE_VORBIS, Decoder, DecoderOptions,
    },
    errors::Error,
    formats::{FormatOptions, SeekMode, SeekTo},
    io::{MediaSource, MediaSourceStream, MediaSourceStreamOptions},
    meta::{MetadataOptions, StandardTagKey, Value},
    probe::{Hint, ProbeResult},
    units::TimeBase,
};

use super::{AudioDecoder, AudioPacket, AudioPacketPosition, DecoderError, DecoderResult};

use crate::{NUM_CHANNELS, SAMPLE_RATE, player::NormalisationData, symphonia_util};

/// Default preroll window (in PCM frames at [`SAMPLE_RATE`], ~93 ms) decoded
/// ahead of `target_frame` for overlapped-window codecs (AAC, Opus, MP1, MP2).
const DEFAULT_SEEK_PREROLL_FRAMES: u64 = 4096;

/// Preroll window for Ogg Vorbis (~186 ms at 44.1 kHz).
///
/// After [`Decoder::reset`], `VorbisDecoder` discards its first packet to
/// prime MDCT overlap-add state, and `OggReader` discards a leading
/// page-continued packet. Up to two maximum-size Vorbis I blocks
/// (`blocksize_1 = 8192`, 4096 frames each) can therefore be dropped right
/// after a seek.
const VORBIS_SEEK_PREROLL_FRAMES: u64 = 8192;

/// Preroll window for MPEG Layer III (~261 ms at 44.1 kHz, 10 frames of 1152
/// samples).
///
/// Covers the worst-case 511-byte bit reservoir even at low bitrates (down to
/// 32 kbps) plus MDCT overlap-add and 32-band polyphase synthesis filterbank
/// warm-up.
const MP3_SEEK_PREROLL_FRAMES: u64 = 10 * 1152;

struct DecodedRawPacket {
    raw_start_frame: u64,
    raw_end_frame: u64,
    skipped: bool,
    samples: Vec<f64>,
}

pub struct SymphoniaDecoder {
    probe_result: ProbeResult,
    decoder: Box<dyn Decoder>,
    sample_buffer: Option<SampleBuffer<f64>>,
    track_id: u32,
    origin_frame: u64,
    current_frame: u64,
    buffered_packet: Option<(AudioPacketPosition, Vec<f64>)>,
}

#[derive(Default)]
pub(crate) struct LocalFileMetadata {
    pub name: Option<String>,
    pub language: Option<String>,
    pub album: Option<String>,
    pub artists: Option<String>,
    pub album_artists: Option<String>,
    pub number: Option<u32>,
    pub disc_number: Option<u32>,
}

impl SymphoniaDecoder {
    pub fn new<R>(input: R, hint: Hint) -> DecoderResult<Self>
    where
        R: MediaSource + 'static,
    {
        let mss_opts = MediaSourceStreamOptions {
            buffer_len: librespot_audio::AudioFetchParams::get().minimum_download_size,
        };
        let mss = MediaSourceStream::new(Box::new(input), mss_opts);

        let format_opts = FormatOptions {
            enable_gapless: true,
            ..Default::default()
        };
        let metadata_opts: MetadataOptions = Default::default();

        let probe_result =
            symphonia::default::get_probe().format(&hint, mss, &format_opts, &metadata_opts)?;

        let format = &probe_result.format;

        let track = format.default_track().ok_or_else(|| {
            DecoderError::SymphoniaDecoder("Could not retrieve default track".into())
        })?;
        let track_id = track.id;

        let decoder_opts: DecoderOptions = Default::default();

        let decoder = symphonia::default::get_codecs().make(&track.codec_params, &decoder_opts)?;

        let rate = decoder.codec_params().sample_rate.ok_or_else(|| {
            DecoderError::SymphoniaDecoder("Could not retrieve sample rate".into())
        })?;

        // TODO: The official client supports local files with sample rates other than 44,100 kHz.
        // To play these accurately, we need to either resample the input audio, or introduce a way
        // to change the player's current sample rate (likely by closing and re-opening the sink
        // with new parameters).
        if rate != SAMPLE_RATE {
            return Err(DecoderError::SymphoniaDecoder(format!(
                "Unsupported sample rate: {rate}"
            )));
        }

        let channels = decoder.codec_params().channels.ok_or_else(|| {
            DecoderError::SymphoniaDecoder("Could not retrieve channel configuration".into())
        })?;
        if channels.count() != NUM_CHANNELS as usize {
            return Err(DecoderError::SymphoniaDecoder(format!(
                "Unsupported number of channels: {channels}"
            )));
        }

        let origin_frame = Self::time_base_ts_to_frames(
            decoder.codec_params().time_base,
            decoder.codec_params().start_ts,
        );

        Ok(Self {
            probe_result,
            decoder,
            // We set the sample buffer when decoding the first full packet,
            // whose duration is also the ideal sample buffer size.
            sample_buffer: None,
            track_id,
            origin_frame,
            current_frame: 0,
            buffered_packet: None,
        })
    }

    pub fn normalisation_data(&mut self) -> Option<NormalisationData> {
        let metadata = symphonia_util::get_latest_metadata(&mut self.probe_result)?;
        let tags = metadata.current()?.tags();

        if tags.is_empty() {
            None
        } else {
            let mut data = NormalisationData::default();

            for tag in tags {
                if let Value::Float(value) = tag.value {
                    match tag.std_key {
                        Some(StandardTagKey::ReplayGainAlbumGain) => data.album_gain_db = value,
                        Some(StandardTagKey::ReplayGainAlbumPeak) => data.album_peak = value,
                        Some(StandardTagKey::ReplayGainTrackGain) => data.track_gain_db = value,
                        Some(StandardTagKey::ReplayGainTrackPeak) => data.track_peak = value,
                        _ => (),
                    }
                }
            }

            Some(data)
        }
    }

    pub(crate) fn local_file_metadata(&mut self) -> Option<LocalFileMetadata> {
        let metadata = symphonia_util::get_latest_metadata(&mut self.probe_result)?;
        let tags = metadata.current()?.tags();
        let mut metadata = LocalFileMetadata::default();

        for tag in tags {
            if let Value::String(value) = &tag.value {
                match tag.std_key {
                    // We could possibly use mem::take here to avoid cloning, but that risks leaving
                    // the audio item metadata in a bad state.
                    Some(StandardTagKey::TrackTitle) => metadata.name = Some(value.clone()),
                    Some(StandardTagKey::Language) => metadata.language = Some(value.clone()),
                    Some(StandardTagKey::Artist) => metadata.artists = Some(value.clone()),
                    Some(StandardTagKey::AlbumArtist) => {
                        metadata.album_artists = Some(value.clone())
                    }
                    Some(StandardTagKey::Album) => metadata.album = Some(value.clone()),
                    Some(StandardTagKey::TrackNumber) => {
                        metadata.number = match value.parse::<u32>() {
                            Ok(value) => Some(value),
                            Err(e) => {
                                warn!(
                                    "Failed to parse local file's track number tag '{value}': {e}"
                                );
                                None
                            }
                        }
                    }
                    Some(StandardTagKey::DiscNumber) => {
                        metadata.disc_number = match value.parse::<u32>() {
                            Ok(value) => Some(value),
                            Err(e) => {
                                warn!(
                                    "Failed to parse local file's disc number tag '{value}': {e}"
                                );
                                None
                            }
                        }
                    }
                    _ => (),
                }
            } else if let Value::UnsignedInt(value) = &tag.value {
                match tag.std_key {
                    Some(StandardTagKey::TrackNumber) => metadata.number = Some(*value as u32),
                    Some(StandardTagKey::DiscNumber) => metadata.disc_number = Some(*value as u32),
                    _ => (),
                }
            } else if let Value::SignedInt(value) = &tag.value {
                match tag.std_key {
                    Some(StandardTagKey::TrackNumber) => metadata.number = Some(*value as u32),
                    Some(StandardTagKey::DiscNumber) => metadata.disc_number = Some(*value as u32),
                    _ => (),
                }
            }
        }

        Some(metadata)
    }

    #[inline]
    fn time_base_ts_to_frames(time_base: Option<TimeBase>, ts: u64) -> u64 {
        match time_base {
            Some(tb) if tb.numer == 1 && tb.denom == SAMPLE_RATE => ts,
            Some(tb) if tb.denom > 0 => {
                let num = u128::from(ts) * u128::from(tb.numer) * u128::from(SAMPLE_RATE);
                let den = u128::from(tb.denom);
                ((num + den / 2) / den).min(u128::from(u64::MAX)) as u64
            }
            _ => ts,
        }
    }

    #[inline]
    fn time_base_frames_to_ts(time_base: Option<TimeBase>, abs_frame: u64) -> u64 {
        match time_base {
            Some(tb) if tb.numer == 1 && tb.denom == SAMPLE_RATE => abs_frame,
            Some(tb) if tb.numer > 0 => {
                // Floor division so seeking never overshoots `abs_frame`.
                let num = u128::from(abs_frame) * u128::from(tb.denom);
                let den = u128::from(tb.numer) * u128::from(SAMPLE_RATE);
                (num / den).min(u128::from(u64::MAX)) as u64
            }
            _ => abs_frame,
        }
    }

    #[inline]
    fn ts_to_frames(&self, ts: u64) -> u64 {
        Self::time_base_ts_to_frames(self.decoder.codec_params().time_base, ts)
    }

    #[inline]
    fn ms_to_frames(position_ms: u32) -> u64 {
        // Ceiling division guarantees `frames_to_ms(ms_to_frames(m)) == m` for
        // every millisecond `m` at `SAMPLE_RATE = 44_100`.
        (u64::from(position_ms) * u64::from(SAMPLE_RATE)).div_ceil(1000)
    }

    #[inline]
    fn frames_to_ms(frames: u64) -> u32 {
        ((u128::from(frames) * 1000) / u128::from(SAMPLE_RATE)).min(u128::from(u32::MAX)) as u32
    }

    #[inline]
    fn seek_preroll_frames(&self) -> u64 {
        match self.decoder.codec_params().codec {
            CODEC_TYPE_MP3 => MP3_SEEK_PREROLL_FRAMES,
            CODEC_TYPE_VORBIS => VORBIS_SEEK_PREROLL_FRAMES,
            CODEC_TYPE_MP1 | CODEC_TYPE_MP2 | CODEC_TYPE_AAC | CODEC_TYPE_OPUS => {
                DEFAULT_SEEK_PREROLL_FRAMES
            }
            _ => 0,
        }
    }

    /// Decodes the next non-empty packet for `self.track_id` whose raw end
    /// frame is strictly greater than `skip_until_abs_frame`.
    ///
    /// Packets ending at or before `skip_until_abs_frame` (preroll or
    /// pre-origin packets) still run through `self.decoder.decode` to advance
    /// codec state, without interleaving or allocating a `Vec<f64>`.
    fn decode_next_raw(
        &mut self,
        skip_until_abs_frame: u64,
        last_abs_frame: &mut u64,
    ) -> DecoderResult<Option<DecodedRawPacket>> {
        let mut skipped = false;
        let channels = usize::from(NUM_CHANNELS);

        loop {
            let packet = match self.probe_result.format.next_packet() {
                Ok(packet) => packet,
                Err(Error::IoError(err)) => {
                    if err.kind() == io::ErrorKind::UnexpectedEof {
                        return Ok(None);
                    } else {
                        return Err(DecoderError::SymphoniaDecoder(err.to_string()));
                    }
                }
                Err(err) => {
                    return Err(err.into());
                }
            };

            if packet.track_id() != self.track_id {
                continue;
            }

            let raw_start_frame = self.ts_to_frames(packet.ts());

            match self.decoder.decode(&packet) {
                Ok(decoded) => {
                    let pkt_frames = decoded.frames() as u64;
                    if pkt_frames == 0 {
                        *last_abs_frame = (*last_abs_frame).max(raw_start_frame);
                        self.current_frame = last_abs_frame.saturating_sub(self.origin_frame);
                        continue;
                    }

                    if decoded.spec().channels.count() != channels {
                        return Err(DecoderError::SymphoniaDecoder(format!(
                            "Unsupported number of channels: {}",
                            decoded.spec().channels
                        )));
                    }

                    let raw_end_frame = raw_start_frame.saturating_add(pkt_frames);
                    *last_abs_frame = raw_end_frame;

                    if raw_end_frame <= skip_until_abs_frame {
                        skipped = false;
                        self.current_frame = raw_end_frame.saturating_sub(self.origin_frame);
                        continue;
                    }

                    let needed_samples = decoded.frames().saturating_mul(channels);
                    let sample_buffer = match self.sample_buffer.as_mut() {
                        Some(buffer) if buffer.capacity() >= needed_samples => buffer,
                        _ => {
                            let spec = *decoded.spec();
                            let duration = decoded.capacity() as u64;
                            self.sample_buffer.insert(SampleBuffer::new(duration, spec))
                        }
                    };

                    sample_buffer.copy_interleaved_ref(decoded);
                    return Ok(Some(DecodedRawPacket {
                        raw_start_frame,
                        raw_end_frame,
                        skipped,
                        samples: sample_buffer.samples().to_vec(),
                    }));
                }
                Err(Error::DecodeError(_)) => {
                    // The packet failed to decode due to corrupted or invalid data, get a new
                    // packet and try again.
                    warn!(
                        "Skipping malformed audio packet at {} ms",
                        Self::frames_to_ms(raw_start_frame.saturating_sub(self.origin_frame))
                    );
                    skipped = true;
                    continue;
                }
                Err(err) => return Err(err.into()),
            }
        }
    }
}

impl AudioDecoder for SymphoniaDecoder {
    fn seek(&mut self, position_ms: u32) -> Result<u32, DecoderError> {
        let target_frame = Self::ms_to_frames(position_ms);
        let actual_frame = self.seek_exact(target_frame)?;
        Ok(Self::frames_to_ms(actual_frame))
    }

    fn seek_exact(&mut self, mut target_frame: u64) -> Result<u64, DecoderError> {
        let codec_params = self.decoder.codec_params();
        let time_base = codec_params.time_base;
        let start_ts = codec_params.start_ts;
        let n_frames = codec_params.n_frames;

        let total_frames = n_frames.map(|n| Self::time_base_ts_to_frames(time_base, n));
        if let Some(total) = total_frames {
            if target_frame > total {
                target_frame = total;
            }
        }

        let preroll = if target_frame > 0 {
            self.seek_preroll_frames()
        } else {
            0
        };
        let mut seek_frame = target_frame.saturating_sub(preroll);
        // Demuxers (e.g. FLAC) can return UnexpectedEof when seeking to the
        // exclusive end timestamp `n_frames`; step back into the final frame
        // and let the decode loop drain cleanly to EOF.
        if let Some(total) = total_frames {
            if total > 0 && seek_frame >= total {
                seek_frame = total - 1;
            }
        }

        let abs_seek_frame = self.origin_frame.saturating_add(seek_frame);
        let mut ts = Self::time_base_frames_to_ts(time_base, abs_seek_frame).max(start_ts);
        if let Some(n_frames) = n_frames {
            let max_ts = start_ts.saturating_add(n_frames.saturating_sub(1));
            ts = ts.min(max_ts);
        }

        let seek_to = SeekTo::TimeStamp {
            ts,
            track_id: self.track_id,
        };

        // Do not mutate `buffered_packet`, `decoder`, or `current_frame` until
        // `format.seek` succeeds so failed seeks leave state intact.
        let seeked = self.probe_result.format.seek(SeekMode::Accurate, seek_to)?;
        self.buffered_packet = None;
        // Seeking is a `FormatReader` operation, so the decoder cannot
        // reliably know when a seek took place. Reset it to avoid glitches.
        self.decoder.reset();

        let mut last_abs_frame = self.ts_to_frames(seeked.actual_ts);
        self.current_frame = last_abs_frame.saturating_sub(self.origin_frame);

        // Seeking to frame 0 requires no pre-target trimming when the demuxer
        // landed at `origin_frame`; avoid decoding a packet eagerly during
        // initial track load.
        if target_frame == 0 && last_abs_frame == self.origin_frame {
            return Ok(0);
        }

        let abs_target = self.origin_frame.saturating_add(target_frame);
        let channels = usize::from(NUM_CHANNELS);

        match self.decode_next_raw(abs_target, &mut last_abs_frame)? {
            Some(mut pkt) => {
                let actual_abs_frame = if pkt.raw_start_frame < abs_target {
                    let trim_frames = usize::try_from(abs_target - pkt.raw_start_frame)
                        .unwrap_or(usize::MAX)
                        .min(pkt.samples.len() / channels);
                    pkt.samples.drain(..trim_frames * channels);
                    abs_target
                } else {
                    pkt.raw_start_frame
                };

                let actual_frame = actual_abs_frame.saturating_sub(self.origin_frame);
                let pos = AudioPacketPosition {
                    position_ms: Self::frames_to_ms(actual_frame),
                    skipped: pkt.skipped,
                };
                self.buffered_packet = Some((pos, pkt.samples));
                self.current_frame = actual_frame;
                Ok(actual_frame)
            }
            None => {
                let eof_frame = last_abs_frame.saturating_sub(self.origin_frame);
                self.current_frame = eof_frame;
                Ok(eof_frame)
            }
        }
    }

    fn position_frames(&self) -> Option<u64> {
        Some(self.current_frame)
    }

    fn next_packet(&mut self) -> DecoderResult<Option<(AudioPacketPosition, AudioPacket)>> {
        let channels = usize::from(NUM_CHANNELS);

        if let Some((pos, samples)) = self.buffered_packet.take() {
            self.current_frame = self
                .current_frame
                .saturating_add((samples.len() / channels) as u64);
            return Ok(Some((pos, AudioPacket::Samples(samples))));
        }

        let mut last_abs_frame = self.origin_frame.saturating_add(self.current_frame);
        match self.decode_next_raw(self.origin_frame, &mut last_abs_frame)? {
            Some(mut pkt) => {
                let rel_start = if pkt.raw_start_frame < self.origin_frame {
                    let trim_frames = usize::try_from(self.origin_frame - pkt.raw_start_frame)
                        .unwrap_or(usize::MAX)
                        .min(pkt.samples.len() / channels);
                    pkt.samples.drain(..trim_frames * channels);
                    0
                } else {
                    pkt.raw_start_frame - self.origin_frame
                };
                self.current_frame = pkt.raw_end_frame.saturating_sub(self.origin_frame);
                let packet_position = AudioPacketPosition {
                    position_ms: Self::frames_to_ms(rel_start),
                    skipped: pkt.skipped,
                };
                Ok(Some((packet_position, AudioPacket::Samples(pkt.samples))))
            }
            None => Ok(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        borrow::Cow,
        collections::VecDeque,
        io::Cursor,
        sync::{Arc, Mutex},
    };
    use symphonia::core::{
        audio::{AudioBuffer, AudioBufferRef, Channels, Signal, SignalSpec},
        codecs::{CODEC_TYPE_PCM_F64LE, CodecDescriptor, CodecParameters, FinalizeResult},
        errors::{Result as SymphoniaResult, SeekErrorKind},
        formats::{Cue, FormatReader, Packet, SeekedTo, Track},
        meta::{Metadata, MetadataLog},
        probe::ProbedMetadata,
    };

    #[derive(Debug, PartialEq, Eq)]
    enum RecordedSeek {
        TimeStamp { ts: u64, track_id: u32 },
        Time,
    }

    fn flac_crc8(bytes: &[u8]) -> u8 {
        let mut crc: u8 = 0;
        for &b in bytes {
            crc ^= b;
            for _ in 0..8 {
                crc = if (crc & 0x80) != 0 {
                    (crc << 1) ^ 0x07
                } else {
                    crc << 1
                };
            }
        }
        crc
    }

    fn flac_crc16(bytes: &[u8]) -> u16 {
        let mut crc: u16 = 0;
        for &b in bytes {
            crc ^= u16::from(b) << 8;
            for _ in 0..8 {
                crc = if (crc & 0x8000) != 0 {
                    (crc << 1) ^ 0x8005
                } else {
                    crc << 1
                };
            }
        }
        crc
    }

    /// Build a valid 44.1 kHz, 16-bit stereo fixed-blocksize (4096) VERBATIM FLAC stream
    /// encoding `frames` (pairs of `(left, right)` i16 samples).
    fn encode_verbatim_flac(frames: &[(i16, i16)], write_total_samples: bool) -> Vec<u8> {
        const BLOCK_SIZE: usize = 4096;
        assert_eq!(frames.len() % BLOCK_SIZE, 0);
        // Single-byte UTF-8 coded FLAC frame number supports 0..128 blocks.
        assert!(frames.len() / BLOCK_SIZE <= 128);

        let mut out = Vec::new();
        out.extend_from_slice(b"fLaC");

        // STREAMINFO (last metadata block = 0x80, length = 34)
        out.push(0x80);
        out.extend_from_slice(&[0x00, 0x00, 34]);
        out.extend_from_slice(&(BLOCK_SIZE as u16).to_be_bytes());
        out.extend_from_slice(&(BLOCK_SIZE as u16).to_be_bytes());
        out.extend_from_slice(&[0u8; 6]); // min/max frame size unknown
        let total = if write_total_samples {
            frames.len() as u64
        } else {
            0
        };
        let packed: u64 = (u64::from(SAMPLE_RATE) << 44)
            | (1u64 << 41) // channels - 1 = 1 (stereo)
            | (15u64 << 36) // bits_per_sample - 1 = 15 (16-bit)
            | (total & ((1u64 << 36) - 1));
        out.extend_from_slice(&packed.to_be_bytes());
        out.extend_from_slice(&[0u8; 16]); // MD5 unset

        for (block_idx, chunk) in frames.chunks_exact(BLOCK_SIZE).enumerate() {
            let mut frame = Vec::with_capacity(BLOCK_SIZE * 4 + 16);
            frame.extend_from_slice(&[0xFF, 0xF8, 0xC9, 0x18, block_idx as u8]);
            let hdr_crc = flac_crc8(&frame);
            frame.push(hdr_crc);

            // Left channel VERBATIM subframe
            frame.push(0x02);
            for &(l, _) in chunk {
                frame.extend_from_slice(&l.to_be_bytes());
            }
            // Right channel VERBATIM subframe
            frame.push(0x02);
            for &(_, r) in chunk {
                frame.extend_from_slice(&r.to_be_bytes());
            }

            let footer_crc = flac_crc16(&frame);
            frame.extend_from_slice(&footer_crc.to_be_bytes());
            out.extend_from_slice(&frame);
        }

        out
    }

    fn open_test_flac(pcm: &[(i16, i16)], write_total_samples: bool) -> SymphoniaDecoder {
        let flac_bytes = encode_verbatim_flac(pcm, write_total_samples);
        let mut hint = Hint::new();
        hint.with_extension("flac");
        SymphoniaDecoder::new(Cursor::new(flac_bytes), hint).expect("open verbatim flac")
    }

    #[derive(Clone)]
    enum MockPacketKind {
        Frames {
            frames: usize,
            base: f64,
            channels: Channels,
        },
        DecodeError,
        IoError(io::ErrorKind),
    }

    #[derive(Clone)]
    struct MockPacket {
        track_id: u32,
        ts: u64,
        dur: u64,
        kind: MockPacketKind,
    }

    struct MockFormatReader {
        tracks: Vec<Track>,
        packets: Arc<Vec<MockPacket>>,
        cursor: usize,
        metadata: MetadataLog,
        seek_log: Arc<Mutex<Vec<RecordedSeek>>>,
        seek_overrides: Arc<Mutex<VecDeque<Result<(usize, u64), SeekErrorKind>>>>,
    }

    impl FormatReader for MockFormatReader {
        fn try_new(_source: MediaSourceStream, _options: &FormatOptions) -> SymphoniaResult<Self> {
            unreachable!("constructed directly in tests")
        }

        fn cues(&self) -> &[Cue] {
            &[]
        }

        fn metadata(&mut self) -> Metadata<'_> {
            self.metadata.metadata()
        }

        fn seek(&mut self, _mode: SeekMode, to: SeekTo) -> SymphoniaResult<SeekedTo> {
            let (required_ts, track_id) = match to {
                SeekTo::TimeStamp { ts, track_id } => {
                    self.seek_log
                        .lock()
                        .unwrap()
                        .push(RecordedSeek::TimeStamp { ts, track_id });
                    (ts, track_id)
                }
                SeekTo::Time { .. } => {
                    self.seek_log.lock().unwrap().push(RecordedSeek::Time);
                    return Err(Error::SeekError(SeekErrorKind::Unseekable));
                }
            };

            if let Some(override_res) = self.seek_overrides.lock().unwrap().pop_front() {
                let (idx, actual_ts) = override_res.map_err(Error::SeekError)?;
                self.cursor = idx;
                return Ok(SeekedTo {
                    track_id,
                    required_ts,
                    actual_ts,
                });
            }

            let mut best = 0usize;
            for (idx, pkt) in self.packets.iter().enumerate() {
                if pkt.track_id == track_id && pkt.ts <= required_ts {
                    best = idx;
                }
            }
            self.cursor = best;
            let actual_ts = self.packets.get(best).map_or(required_ts, |p| p.ts);
            Ok(SeekedTo {
                track_id,
                required_ts,
                actual_ts,
            })
        }

        fn tracks(&self) -> &[Track] {
            &self.tracks
        }

        fn next_packet(&mut self) -> SymphoniaResult<Packet> {
            let Some(pkt) = self.packets.get(self.cursor) else {
                return Err(Error::IoError(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "mock eof",
                )));
            };
            let idx = self.cursor;
            self.cursor += 1;
            Ok(Packet::new_from_boxed_slice(
                pkt.track_id,
                pkt.ts,
                pkt.dur,
                idx.to_le_bytes().to_vec().into_boxed_slice(),
            ))
        }

        fn into_inner(self: Box<Self>) -> MediaSourceStream {
            unreachable!("not used in tests")
        }
    }

    struct MockDecoder {
        params: CodecParameters,
        packets: Arc<Vec<MockPacket>>,
        buf: AudioBuffer<f64>,
        drop_first_after_reset: bool,
        just_reset: bool,
    }

    impl Decoder for MockDecoder {
        fn try_new(_params: &CodecParameters, _options: &DecoderOptions) -> SymphoniaResult<Self> {
            unreachable!("constructed directly in tests")
        }

        fn supported_codecs() -> &'static [CodecDescriptor] {
            &[]
        }

        fn reset(&mut self) {
            self.just_reset = true;
            self.buf.clear();
        }

        fn codec_params(&self) -> &CodecParameters {
            &self.params
        }

        fn decode(&mut self, packet: &Packet) -> SymphoniaResult<AudioBufferRef<'_>> {
            let idx = usize::from_le_bytes(packet.buf().try_into().unwrap());
            let pkt = &self.packets[idx];

            if self.drop_first_after_reset && self.just_reset {
                self.just_reset = false;
                self.buf = AudioBuffer::new(
                    0,
                    SignalSpec::new(SAMPLE_RATE, Channels::FRONT_LEFT | Channels::FRONT_RIGHT),
                );
                return Ok(AudioBufferRef::F64(Cow::Borrowed(&self.buf)));
            }
            self.just_reset = false;

            match pkt.kind {
                MockPacketKind::Frames {
                    frames,
                    base,
                    channels,
                } => {
                    let mut buf = AudioBuffer::<f64>::new(
                        frames as u64,
                        SignalSpec::new(SAMPLE_RATE, channels),
                    );
                    buf.render_reserved(Some(frames));
                    let ch_count = channels.count();
                    for ch in 0..ch_count {
                        let sign = if ch % 2 == 0 { 1.0 } else { -1.0 };
                        let plane = buf.chan_mut(ch);
                        for (i, sample) in plane.iter_mut().enumerate() {
                            *sample = sign * (base + i as f64);
                        }
                    }
                    self.buf = buf;
                    Ok(AudioBufferRef::F64(Cow::Borrowed(&self.buf)))
                }
                MockPacketKind::DecodeError => Err(Error::DecodeError("mock decode error")),
                MockPacketKind::IoError(kind) => {
                    Err(Error::IoError(io::Error::new(kind, "mock io error")))
                }
            }
        }

        fn finalize(&mut self) -> FinalizeResult {
            FinalizeResult::default()
        }

        fn last_decoded(&self) -> AudioBufferRef<'_> {
            AudioBufferRef::F64(Cow::Borrowed(&self.buf))
        }
    }

    fn stereo_channels() -> Channels {
        Channels::FRONT_LEFT | Channels::FRONT_RIGHT
    }

    fn stereo_pkt(ts: u64, frames: usize, base: f64) -> MockPacket {
        MockPacket {
            track_id: 0,
            ts,
            dur: frames as u64,
            kind: MockPacketKind::Frames {
                frames,
                base,
                channels: stereo_channels(),
            },
        }
    }

    fn empty_probed_metadata() -> ProbedMetadata {
        let flac_bytes = encode_verbatim_flac(&[(0, 0); 4096], true);
        let mss = MediaSourceStream::new(Box::new(Cursor::new(flac_bytes)), Default::default());
        let mut hint = Hint::new();
        hint.with_extension("flac");
        symphonia::default::get_probe()
            .format(&hint, mss, &Default::default(), &Default::default())
            .expect("probe empty metadata")
            .metadata
    }

    fn make_mock_decoder(
        params: CodecParameters,
        packets: Vec<MockPacket>,
        drop_first_after_reset: bool,
    ) -> (
        SymphoniaDecoder,
        Arc<Mutex<Vec<RecordedSeek>>>,
        Arc<Mutex<VecDeque<Result<(usize, u64), SeekErrorKind>>>>,
    ) {
        let packets = Arc::new(packets);
        let seek_log = Arc::new(Mutex::new(Vec::new()));
        let seek_overrides = Arc::new(Mutex::new(VecDeque::new()));
        let track_id = 0u32;
        let origin_frame =
            SymphoniaDecoder::time_base_ts_to_frames(params.time_base, params.start_ts);

        let format = MockFormatReader {
            tracks: vec![Track::new(track_id, params.clone())],
            packets: Arc::clone(&packets),
            cursor: 0,
            metadata: MetadataLog::default(),
            seek_log: Arc::clone(&seek_log),
            seek_overrides: Arc::clone(&seek_overrides),
        };
        let decoder = MockDecoder {
            params,
            packets,
            buf: AudioBuffer::new(0, SignalSpec::new(SAMPLE_RATE, stereo_channels())),
            drop_first_after_reset,
            just_reset: false,
        };

        let symphonia = SymphoniaDecoder {
            probe_result: ProbeResult {
                format: Box::new(format),
                metadata: empty_probed_metadata(),
            },
            decoder: Box::new(decoder),
            sample_buffer: None,
            track_id,
            origin_frame,
            current_frame: 0,
            buffered_packet: None,
        };
        (symphonia, seek_log, seek_overrides)
    }

    #[test]
    fn seek_exact_lands_on_single_sample_forward_backward_and_block_boundary() {
        // 4 blocks of 4096 frames = 16,384 frames; place a unique impulse at frame 10,000
        // (mid-block inside block 2 at offset 1808).
        const TOTAL_FRAMES: usize = 4 * 4096;
        const IMPULSE_FRAME: usize = 10_000;
        let mut pcm = vec![(0i16, 0i16); TOTAL_FRAMES];
        pcm[IMPULSE_FRAME] = (20_000, -15_000);
        // Tag frames 4095 and 4096 across a block boundary, plus final sample.
        pcm[4095] = (10_000, 10_000);
        pcm[4096] = (-10_000, -10_000);
        pcm[TOTAL_FRAMES - 1] = (25_000, -25_000);

        let mut decoder = open_test_flac(&pcm, true);

        // Consecutive seek_exact calls without an intervening next_packet().
        assert_eq!(decoder.seek_exact(2_000).expect("first seek"), 2_000);
        let target = (IMPULSE_FRAME - 5) as u64;
        let actual = decoder.seek_exact(target).expect("second seek mid-block");
        assert_eq!(actual, target);
        assert_eq!(decoder.position_frames(), Some(target));

        let (_pos, pkt) = decoder
            .next_packet()
            .expect("decode first packet")
            .expect("packet present");
        let samples = pkt.samples().expect("pcm samples");
        for offset in 0..5 {
            assert_eq!(samples[offset * 2], 0.0, "frame before impulse non-zero");
            assert_eq!(samples[offset * 2 + 1], 0.0);
        }
        assert!(
            (samples[5 * 2] - (20_000.0 / 32768.0)).abs() < 1e-6,
            "left impulse misplaced or wrong amplitude: {}",
            samples[5 * 2]
        );
        assert!(
            (samples[5 * 2 + 1] - (-15_000.0 / 32768.0)).abs() < 1e-6,
            "right impulse misplaced or wrong amplitude: {}",
            samples[5 * 2 + 1]
        );
        // Block 2 ends at 3 * 4096 = 12,288.
        assert_eq!(decoder.position_frames(), Some(3 * 4096));

        // Backward seek to exact block boundary - 1 (frame 4095) and verify boundary continuity.
        assert_eq!(decoder.seek_exact(4095).expect("seek boundary-1"), 4095);
        assert_eq!(decoder.position_frames(), Some(4095));
        let (_, pkt_a) = decoder.next_packet().unwrap().unwrap();
        let s_a = pkt_a.samples().unwrap();
        assert_eq!(s_a.len(), 2); // exactly 1 frame left in block 0
        assert!((s_a[0] - (10_000.0 / 32768.0)).abs() < 1e-6);
        assert_eq!(decoder.position_frames(), Some(4096));

        let (_, pkt_b) = decoder.next_packet().unwrap().unwrap();
        let s_b = pkt_b.samples().unwrap();
        assert!((s_b[0] - (-10_000.0 / 32768.0)).abs() < 1e-6);
        assert_eq!(decoder.position_frames(), Some(8192));

        // Seek to final single frame (total - 1).
        let last_idx = (TOTAL_FRAMES - 1) as u64;
        assert_eq!(
            decoder.seek_exact(last_idx).expect("seek last frame"),
            last_idx
        );
        assert_eq!(decoder.position_frames(), Some(last_idx));
        let (_, pkt_last) = decoder.next_packet().unwrap().unwrap();
        let s_last = pkt_last.samples().unwrap();
        assert_eq!(s_last.len(), 2);
        assert!((s_last[0] - (25_000.0 / 32768.0)).abs() < 1e-6);
        assert!((s_last[1] - (-25_000.0 / 32768.0)).abs() < 1e-6);
        assert_eq!(decoder.position_frames(), Some(TOTAL_FRAMES as u64));
        assert!(decoder.next_packet().unwrap().is_none());
    }

    #[test]
    fn seek_exact_zero_and_past_eof_clamping_and_unknown_duration() {
        const TOTAL_FRAMES: usize = 2 * 4096;
        let mut pcm = vec![(0i16, 0i16); TOTAL_FRAMES];
        pcm[0] = (12_345, -12_345);
        pcm[5000] = (18_000, -18_000);
        pcm[TOTAL_FRAMES - 1] = (23_456, -23_456);

        let mut decoder = open_test_flac(&pcm, true);

        // Seek past EOF clamps cleanly to TOTAL_FRAMES and subsequent next_packet yields None.
        let eof = decoder
            .seek_exact(TOTAL_FRAMES as u64 + 50_000)
            .expect("seek past EOF should saturate");
        assert_eq!(eof, TOTAL_FRAMES as u64);
        assert_eq!(decoder.position_frames(), Some(TOTAL_FRAMES as u64));
        assert!(decoder.next_packet().unwrap().is_none());

        // Seek back to 0 from EOF works without eager decode and starts at frame 0.
        assert_eq!(decoder.seek_exact(0).expect("seek to 0"), 0);
        assert_eq!(decoder.position_frames(), Some(0));
        let (pos, pkt) = decoder.next_packet().unwrap().unwrap();
        assert_eq!(pos.position_ms, 0);
        let s = pkt.samples().unwrap();
        assert!((s[0] - (12_345.0 / 32768.0)).abs() < 1e-6);
        assert_eq!(decoder.position_frames(), Some(4096));

        // Unknown-duration FLAC (`n_frames == None`): in-range seeks are sample-exact,
        // and past-EOF seek returns an error without discarding the previously buffered packet.
        let mut unknown_len = open_test_flac(&pcm, false);
        assert_eq!(unknown_len.decoder.codec_params().n_frames, None);
        assert_eq!(
            unknown_len.seek_exact(5000).expect("seek unknown len"),
            5000
        );
        assert!(
            unknown_len
                .seek_exact(TOTAL_FRAMES as u64 + 50_000)
                .is_err()
        );
        assert_eq!(unknown_len.position_frames(), Some(5000));
        let (_, pkt_u) = unknown_len.next_packet().unwrap().unwrap();
        assert!((pkt_u.samples().unwrap()[0] - (18_000.0 / 32768.0)).abs() < 1e-6);
    }

    #[test]
    fn seek_ms_round_trips_accurately_and_uses_exact_trim() {
        // 4 blocks = 16,384 frames (~371 ms).
        const TOTAL_FRAMES: usize = 4 * 4096;
        let mut pcm = vec![(0i16, 0i16); TOTAL_FRAMES];
        let target_ms = 200u32;
        let target_frame = SymphoniaDecoder::ms_to_frames(target_ms) as usize;
        pcm[target_frame] = (16_384, -16_384);

        let mut decoder = open_test_flac(&pcm, true);
        let actual_ms = decoder.seek(target_ms).expect("seek 200 ms");
        assert_eq!(actual_ms, target_ms);
        assert_eq!(decoder.position_frames(), Some(target_frame as u64));

        let (pos, pkt) = decoder.next_packet().unwrap().unwrap();
        assert_eq!(pos.position_ms, target_ms);
        let s = pkt.samples().unwrap();
        assert!((s[0] - 0.5).abs() < 1e-6);
        assert!((s[1] + 0.5).abs() < 1e-6);

        // Verify exact ms -> frames -> ms round-trip including u32::MAX and u64::MAX saturation.
        for ms in [0u32, 1, 2, 10, 23, 46, 100, 999, 1000, 123_456, u32::MAX] {
            let f = SymphoniaDecoder::ms_to_frames(ms);
            assert_eq!(SymphoniaDecoder::frames_to_ms(f), ms);
        }
        assert_eq!(SymphoniaDecoder::frames_to_ms(u64::MAX), u32::MAX);
    }

    #[test]
    fn seek_exact_real_mp3_cbr_stream_exercises_preroll() {
        // 40 frames of valid MPEG-1 Layer III 128 kbps 44.1 kHz stereo silence
        // (417 bytes/frame, 1152 PCM frames/frame = 46,080 frames total > MP3_SEEK_PREROLL_FRAMES).
        const NUM_FRAMES: usize = 40;
        const FRAME_BYTES: usize = 417;
        const SAMPLES_PER_FRAME: u64 = 1152;
        let mut mp3 = Vec::with_capacity(NUM_FRAMES * FRAME_BYTES);
        for _ in 0..NUM_FRAMES {
            mp3.extend_from_slice(&[0xFF, 0xFB, 0x90, 0x00]);
            mp3.resize(mp3.len() + FRAME_BYTES - 4, 0u8);
        }

        let mut hint = Hint::new();
        hint.with_extension("mp3");
        let mut decoder = SymphoniaDecoder::new(Cursor::new(mp3), hint).expect("open cbr mp3");
        assert_eq!(decoder.seek_preroll_frames(), MP3_SEEK_PREROLL_FRAMES);

        // Test targets below, at, and above MP3_SEEK_PREROLL_FRAMES, forward and backward.
        for target in [
            0u64,
            1,
            517,
            5000,
            MP3_SEEK_PREROLL_FRAMES,
            25_000,
            44_000,
            1234,
        ] {
            let actual = decoder.seek_exact(target).expect("mp3 seek_exact");
            assert_eq!(actual, target);
            assert_eq!(decoder.position_frames(), Some(target));
            let (_, pkt) = decoder
                .next_packet()
                .expect("mp3 next_packet")
                .expect("mp3 packet present");
            assert!(!pkt.samples().unwrap().is_empty());
            assert!(decoder.position_frames().unwrap() > target);
            assert!(decoder.position_frames().unwrap() <= NUM_FRAMES as u64 * SAMPLES_PER_FRAME);
        }
    }

    #[test]
    fn time_base_rational_conversions_are_exact() {
        let identity = Some(TimeBase::new(1, SAMPLE_RATE));
        assert_eq!(
            SymphoniaDecoder::time_base_ts_to_frames(identity, 12_345),
            12_345
        );
        assert_eq!(
            SymphoniaDecoder::time_base_frames_to_ts(identity, 12_345),
            12_345
        );

        let millis = Some(TimeBase::new(1, 1000));
        assert_eq!(
            SymphoniaDecoder::time_base_ts_to_frames(millis, 1000),
            u64::from(SAMPLE_RATE)
        );
        assert_eq!(SymphoniaDecoder::time_base_ts_to_frames(millis, 5), 221); // round(220.5)
        assert_eq!(SymphoniaDecoder::time_base_frames_to_ts(millis, 441), 10);
        assert_eq!(SymphoniaDecoder::time_base_frames_to_ts(millis, 440), 9); // floor

        let mpeg90k = Some(TimeBase::new(1, 90_000));
        assert_eq!(
            SymphoniaDecoder::time_base_ts_to_frames(mpeg90k, 90_000),
            u64::from(SAMPLE_RATE)
        );
        assert_eq!(
            SymphoniaDecoder::time_base_frames_to_ts(mpeg90k, u64::from(SAMPLE_RATE)),
            90_000
        );

        // None and degenerate 0-numer/0-denom time bases do not panic or divide by zero.
        assert_eq!(SymphoniaDecoder::time_base_ts_to_frames(None, 777), 777);
        assert_eq!(SymphoniaDecoder::time_base_frames_to_ts(None, 777), 777);
        assert_eq!(
            SymphoniaDecoder::time_base_ts_to_frames(Some(TimeBase { numer: 1, denom: 0 }), 42),
            42
        );
        assert_eq!(
            SymphoniaDecoder::time_base_frames_to_ts(
                Some(TimeBase {
                    numer: 0,
                    denom: 1000
                }),
                42
            ),
            42
        );
        assert_eq!(
            SymphoniaDecoder::time_base_ts_to_frames(Some(TimeBase::new(1, 1)), u64::MAX),
            u64::MAX
        );
    }

    #[test]
    fn seek_exact_preserves_state_on_seek_and_decode_errors() {
        let mut params = CodecParameters::new();
        params
            .for_codec(CODEC_TYPE_PCM_F64LE)
            .with_sample_rate(SAMPLE_RATE)
            .with_channels(stereo_channels())
            .with_time_base(TimeBase::new(1, SAMPLE_RATE))
            .with_n_frames(4096);

        let packets = vec![
            stereo_pkt(0, 1024, 0.0),
            stereo_pkt(1024, 1024, 1024.0),
            MockPacket {
                track_id: 0,
                ts: 2048,
                dur: 1024,
                kind: MockPacketKind::IoError(io::ErrorKind::TimedOut),
            },
            stereo_pkt(3072, 1024, 3072.0),
        ];

        let (mut decoder, _log, overrides) = make_mock_decoder(params, packets, false);

        // 1. Seek succeeds and buffers packet at frame 500.
        assert_eq!(decoder.seek_exact(500).unwrap(), 500);
        assert_eq!(decoder.position_frames(), Some(500));

        // 2. Failing format.seek leaves buffered packet and position_frames untouched.
        overrides
            .lock()
            .unwrap()
            .push_back(Err(SeekErrorKind::Unseekable));
        assert!(decoder.seek_exact(1500).is_err());
        assert_eq!(decoder.position_frames(), Some(500));
        let (_, pkt) = decoder.next_packet().unwrap().unwrap();
        assert_eq!(pkt.samples().unwrap()[0], 500.0);
        assert_eq!(decoder.position_frames(), Some(1024));

        // 3. Seek lands at packet 0, consumes packets 0 & 1 during preroll, then fails on packet 2:
        //    position_frames must track the consumed packets (2048), not the stale pre-seek cursor (1024).
        overrides.lock().unwrap().push_back(Ok((0, 0)));
        assert!(decoder.seek_exact(3500).is_err());
        assert_eq!(decoder.position_frames(), Some(2048));
    }

    #[test]
    fn seek_exact_and_next_packet_handle_pre_origin_packets() {
        let mut params = CodecParameters::new();
        params
            .for_codec(CODEC_TYPE_PCM_F64LE)
            .with_sample_rate(SAMPLE_RATE)
            .with_channels(stereo_channels())
            .with_time_base(TimeBase::new(1, SAMPLE_RATE))
            .with_start_ts(1000)
            .with_n_frames(2000);

        let packets = vec![
            // Spans raw frames [500, 1524) => track-relative [-500, 524).
            stereo_pkt(500, 1024, 500.0),
            // Spans raw frames [1524, 2548) => track-relative [524, 1548).
            stereo_pkt(1524, 1024, 1524.0),
        ];

        let (mut decoder, _log, overrides) = make_mock_decoder(params, packets, false);

        // Unbuffered next_packet() from raw 500 must trim the 500 pre-origin frames.
        let (pos0, pkt0) = decoder.next_packet().unwrap().unwrap();
        assert_eq!(pos0.position_ms, 0);
        let s0 = pkt0.samples().unwrap();
        assert_eq!(s0.len(), 524 * 2);
        assert_eq!(s0[0], 1000.0);
        assert_eq!(decoder.position_frames(), Some(524));

        // seek_exact(0) landing on raw ts=500 must NOT take the fast path; it trims to raw 1000.
        overrides.lock().unwrap().push_back(Ok((0, 500)));
        assert_eq!(decoder.seek_exact(0).unwrap(), 0);
        assert_eq!(decoder.position_frames(), Some(0));
        let (_, pkt1) = decoder.next_packet().unwrap().unwrap();
        assert_eq!(pkt1.samples().unwrap().len(), 524 * 2);
        assert_eq!(pkt1.samples().unwrap()[0], 1000.0);
        assert_eq!(decoder.position_frames(), Some(524));

        // seek_exact(200) landing on raw ts=500 must trim 700 frames (500 pre-origin + 200).
        overrides.lock().unwrap().push_back(Ok((0, 500)));
        assert_eq!(decoder.seek_exact(200).unwrap(), 200);
        assert_eq!(decoder.position_frames(), Some(200));
        let (_, pkt2) = decoder.next_packet().unwrap().unwrap();
        assert_eq!(pkt2.samples().unwrap().len(), 324 * 2);
        assert_eq!(pkt2.samples().unwrap()[0], 1200.0);
        assert_eq!(decoder.position_frames(), Some(524));
    }

    #[test]
    fn seek_exact_vorbis_preroll_and_corrupt_packets() {
        let mut params = CodecParameters::new();
        params
            .for_codec(CODEC_TYPE_VORBIS)
            .with_sample_rate(SAMPLE_RATE)
            .with_channels(stereo_channels())
            .with_time_base(TimeBase::new(1, SAMPLE_RATE))
            .with_n_frames(40_960);

        // 10 max-size Vorbis I packets of 4096 frames each = 40,960 frames.
        let packets: Vec<MockPacket> = (0..10)
            .map(|i| stereo_pkt(i as u64 * 4096, 4096, (i * 4096) as f64))
            .collect();

        // Simulate VorbisDecoder dropping its first packet after reset() as a 0-frame primer.
        let (mut decoder, seek_log, overrides) = make_mock_decoder(params, packets, true);
        assert_eq!(decoder.seek_preroll_frames(), VORBIS_SEEK_PREROLL_FRAMES);

        // Even if OggReader drops a leading continued packet (landing on packet 5, ts=20_480)
        // AND VorbisDecoder consumes packet 5 as its MDCT primer, 8192-frame preroll still
        // reaches packet 6 ([24_576, 28_672)) and lands cleanly on 26_000 in a single seek.
        overrides.lock().unwrap().push_back(Ok((5, 20_480)));
        assert_eq!(decoder.seek_exact(26_000).unwrap(), 26_000);
        assert_eq!(
            *seek_log.lock().unwrap(),
            vec![RecordedSeek::TimeStamp {
                ts: 26_000 - VORBIS_SEEK_PREROLL_FRAMES,
                track_id: 0,
            }]
        );
        let (_, pkt) = decoder.next_packet().unwrap().unwrap();
        assert_eq!(pkt.samples().unwrap()[0], 26_000.0);

        // Near-EOF seek with Vorbis preroll primes on an earlier packet and trims final packet.
        seek_log.lock().unwrap().clear();
        assert_eq!(decoder.seek_exact(40_000).unwrap(), 40_000);
        assert_eq!(seek_log.lock().unwrap().len(), 1);
        let (_, pkt_end) = decoder.next_packet().unwrap().unwrap();
        assert_eq!(pkt_end.samples().unwrap()[0], 40_000.0);

        // Corrupt packet at target returns the next valid packet with `skipped = true`.
        let mut corrupt_params = CodecParameters::new();
        corrupt_params
            .for_codec(CODEC_TYPE_PCM_F64LE)
            .with_sample_rate(SAMPLE_RATE)
            .with_channels(stereo_channels())
            .with_time_base(TimeBase::new(1, SAMPLE_RATE))
            .with_n_frames(12_288);
        let corrupt_packets = vec![
            stereo_pkt(0, 4096, 0.0),
            MockPacket {
                track_id: 0,
                ts: 4096,
                dur: 4096,
                kind: MockPacketKind::DecodeError,
            },
            stereo_pkt(8192, 4096, 8192.0),
        ];
        let (mut corrupt_dec, corrupt_log, corrupt_overrides) =
            make_mock_decoder(corrupt_params, corrupt_packets, false);
        corrupt_overrides.lock().unwrap().push_back(Ok((0, 0)));
        assert_eq!(corrupt_dec.seek_exact(5000).unwrap(), 8192);
        assert_eq!(corrupt_log.lock().unwrap().len(), 1);
        let (pos, pkt) = corrupt_dec.next_packet().unwrap().unwrap();
        assert!(pos.skipped);
        assert_eq!(pkt.samples().unwrap()[0], 8192.0);

        // Early preroll DecodeError followed by a clean pre-target packet must NOT bleed
        // `skipped = true` onto the returned target packet.
        let mut preroll_err_params = CodecParameters::new();
        preroll_err_params
            .for_codec(CODEC_TYPE_PCM_F64LE)
            .with_sample_rate(SAMPLE_RATE)
            .with_channels(stereo_channels())
            .with_time_base(TimeBase::new(1, SAMPLE_RATE))
            .with_n_frames(12_288);
        let preroll_err_packets = vec![
            MockPacket {
                track_id: 0,
                ts: 0,
                dur: 4096,
                kind: MockPacketKind::DecodeError,
            },
            stereo_pkt(4096, 4096, 4096.0),
            stereo_pkt(8192, 4096, 8192.0),
        ];
        let (mut preroll_dec, _log, preroll_overrides) =
            make_mock_decoder(preroll_err_params, preroll_err_packets, false);
        preroll_overrides.lock().unwrap().push_back(Ok((0, 0)));
        assert_eq!(preroll_dec.seek_exact(9000).unwrap(), 9000);
        let (pos_clean, pkt_clean) = preroll_dec.next_packet().unwrap().unwrap();
        assert!(!pos_clean.skipped);
        assert_eq!(pkt_clean.samples().unwrap()[0], 9000.0);
    }

    #[test]
    fn seek_exact_non_identity_and_none_time_base() {
        // Non-identity time_base (1/1000) with start_ts=5, n_frames=5:
        // EOF seek must clamp SeekTo::TimeStamp to inclusive max_ts = 5 + (5 - 1) = 9, never 10.
        let mut params = CodecParameters::new();
        params
            .for_codec(CODEC_TYPE_PCM_F64LE)
            .with_sample_rate(SAMPLE_RATE)
            .with_channels(stereo_channels())
            .with_time_base(TimeBase::new(1, 1000))
            .with_start_ts(5)
            .with_n_frames(5);

        let packets = vec![MockPacket {
            track_id: 0,
            ts: 5,
            dur: 5,
            kind: MockPacketKind::Frames {
                frames: 221,
                base: 0.0,
                channels: stereo_channels(),
            },
        }];

        let (mut decoder, seek_log, _overrides) = make_mock_decoder(params, packets, false);
        assert_eq!(decoder.seek_exact(10_000).unwrap(), 221);
        assert_eq!(
            *seek_log.lock().unwrap(),
            vec![RecordedSeek::TimeStamp { ts: 9, track_id: 0 }]
        );

        // time_base == None must issue SeekTo::TimeStamp (not SeekTo::Time).
        let mut none_params = CodecParameters::new();
        none_params
            .for_codec(CODEC_TYPE_PCM_F64LE)
            .with_sample_rate(SAMPLE_RATE)
            .with_channels(stereo_channels())
            .with_n_frames(2048);

        let none_packets = vec![stereo_pkt(0, 1024, 0.0), stereo_pkt(1024, 1024, 1024.0)];

        let (mut none_decoder, none_log, _none_overrides) =
            make_mock_decoder(none_params, none_packets, false);
        assert_eq!(none_decoder.seek_exact(1500).unwrap(), 1500);
        assert_eq!(
            *none_log.lock().unwrap(),
            vec![RecordedSeek::TimeStamp {
                ts: 1500,
                track_id: 0,
            }]
        );
        let (_, pkt) = none_decoder.next_packet().unwrap().unwrap();
        assert_eq!(pkt.samples().unwrap()[0], 1500.0);
    }

    #[test]
    fn decode_skips_zero_frame_packets_preserves_skipped_and_checks_channels() {
        let mut params = CodecParameters::new();
        params
            .for_codec(CODEC_TYPE_PCM_F64LE)
            .with_sample_rate(SAMPLE_RATE)
            .with_channels(stereo_channels())
            .with_time_base(TimeBase::new(1, SAMPLE_RATE));

        let packets = vec![
            MockPacket {
                track_id: 0,
                ts: 0,
                dur: 512,
                kind: MockPacketKind::DecodeError,
            },
            stereo_pkt(512, 0, 0.0),
            stereo_pkt(512, 512, 512.0),
            stereo_pkt(1024, 0, 0.0),
        ];

        let (mut decoder, _log, _overrides) = make_mock_decoder(params.clone(), packets, false);
        let (pos, pkt) = decoder.next_packet().unwrap().unwrap();
        assert!(pos.skipped, "skipped flag must survive 0-frame packets");
        assert_eq!(pkt.samples().unwrap()[0], 512.0);
        assert_eq!(decoder.position_frames(), Some(1024));
        assert!(decoder.next_packet().unwrap().is_none());
        assert_eq!(decoder.position_frames(), Some(1024));

        // Channel mismatch mid-stream returns an error instead of panicking or mis-trimming.
        let bad_packets = vec![MockPacket {
            track_id: 0,
            ts: 0,
            dur: 256,
            kind: MockPacketKind::Frames {
                frames: 256,
                base: 0.0,
                channels: Channels::FRONT_LEFT | Channels::FRONT_RIGHT | Channels::FRONT_CENTRE,
            },
        }];
        let (mut bad_decoder, _log, _overrides) = make_mock_decoder(params, bad_packets, false);
        assert!(bad_decoder.next_packet().is_err());
    }

    #[test]
    fn default_trait_seek_exact_falls_back_to_seek_ms() {
        struct DummyDecoder {
            last_seek_ms: Option<u32>,
        }
        impl AudioDecoder for DummyDecoder {
            fn seek(&mut self, position_ms: u32) -> Result<u32, DecoderError> {
                self.last_seek_ms = Some(position_ms);
                Ok(position_ms)
            }
            fn next_packet(&mut self) -> DecoderResult<Option<(AudioPacketPosition, AudioPacket)>> {
                Ok(None)
            }
        }

        let mut d = DummyDecoder { last_seek_ms: None };
        assert_eq!(d.position_frames(), None);
        let actual = d.seek_exact(u64::from(SAMPLE_RATE)).expect("fallback seek");
        assert_eq!(d.last_seek_ms, Some(1000));
        assert_eq!(actual, u64::from(SAMPLE_RATE));

        // Large target saturates cleanly at u32::MAX ms without overflow.
        let _ = d.seek_exact(u64::MAX).expect("saturating fallback seek");
        assert_eq!(d.last_seek_ms, Some(u32::MAX));
    }
}
