use std::ops::Deref;

use thiserror::Error;

#[cfg(feature = "passthrough-decoder")]
mod passthrough_decoder;
#[cfg(feature = "passthrough-decoder")]
pub use passthrough_decoder::PassthroughDecoder;

mod symphonia_decoder;
pub use symphonia_decoder::SymphoniaDecoder;

#[derive(Error, Debug)]
pub enum DecoderError {
    #[error("Passthrough Decoder Error: {0}")]
    PassthroughDecoder(String),
    #[error("Symphonia Decoder Error: {0}")]
    SymphoniaDecoder(String),
}

pub type DecoderResult<T> = Result<T, DecoderError>;

#[derive(Error, Debug)]
pub enum AudioPacketError {
    #[error("Decoder Raw Error: Can't return Raw on Samples")]
    Raw,
    #[error("Decoder Samples Error: Can't return Samples on Raw")]
    Samples,
}

pub type AudioPacketResult<T> = Result<T, AudioPacketError>;

pub enum AudioPacket {
    Samples(Vec<f64>),
    Raw(Vec<u8>),
}

impl AudioPacket {
    #[inline]
    pub fn samples(&self) -> AudioPacketResult<&[f64]> {
        match self {
            AudioPacket::Samples(s) => Ok(s),
            AudioPacket::Raw(_) => Err(AudioPacketError::Raw),
        }
    }

    #[inline]
    pub fn raw(&self) -> AudioPacketResult<&[u8]> {
        match self {
            AudioPacket::Raw(d) => Ok(d),
            AudioPacket::Samples(_) => Err(AudioPacketError::Samples),
        }
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        match self {
            AudioPacket::Samples(s) => s.is_empty(),
            AudioPacket::Raw(d) => d.is_empty(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct AudioPacketPosition {
    pub position_ms: u32,
    pub skipped: bool,
}

impl Deref for AudioPacketPosition {
    type Target = u32;
    fn deref(&self) -> &Self::Target {
        &self.position_ms
    }
}

pub trait AudioDecoder {
    fn seek(&mut self, position_ms: u32) -> Result<u32, DecoderError>;
    fn next_packet(&mut self) -> DecoderResult<Option<(AudioPacketPosition, AudioPacket)>>;

    /// Seek to an exact 0-based PCM frame index at [`crate::SAMPLE_RATE`],
    /// relative to the start of the track (independent of container
    /// `start_ts`).
    ///
    /// Returns the actual track-relative frame index positioned at. This may
    /// differ from `target_frame` if the request is clamped to EOF (when track
    /// duration is known, after which [`Self::next_packet`] returns
    /// `Ok(None)`), if corrupted packets are skipped, or if the decoder falls
    /// back to millisecond seeking. When track duration is unknown and the
    /// container cannot seek past EOF, an error may be returned.
    ///
    /// Decoders that do not support sample-accurate seeking (such as
    /// passthrough decoders) fall back to millisecond seeking with
    /// round-to-nearest conversion.
    fn seek_exact(&mut self, target_frame: u64) -> Result<u64, DecoderError> {
        let rate = u128::from(crate::SAMPLE_RATE);
        let position_ms =
            ((u128::from(target_frame) * 1000 + rate / 2) / rate).min(u128::from(u32::MAX)) as u32;
        let actual_ms = self.seek(position_ms)?;
        Ok(((u128::from(actual_ms) * rate + 500) / 1000) as u64)
    }

    /// Current track-relative stream position in 0-based PCM frames at
    /// [`crate::SAMPLE_RATE`] (the frame index of the next sample to be
    /// returned by [`Self::next_packet`]).
    ///
    /// Returns `None` for decoders that do not track frame-accurate positions.
    fn position_frames(&self) -> Option<u64> {
        None
    }
}

impl From<DecoderError> for librespot_core::error::Error {
    fn from(err: DecoderError) -> Self {
        librespot_core::error::Error::aborted(err)
    }
}

impl From<symphonia::core::errors::Error> for DecoderError {
    fn from(err: symphonia::core::errors::Error) -> Self {
        Self::SymphoniaDecoder(err.to_string())
    }
}
