use crate::symphonia_util;
use librespot_core::{Error, SpotifyUri};
use std::{
    collections::{HashMap, HashSet},
    fs,
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::{LazyLock, Mutex, PoisonError},
    time::{Duration, SystemTime},
};
use symphonia::core::{
    formats::FormatOptions,
    io::{MediaSource, MediaSourceStream},
    meta::{MetadataOptions, StandardTagKey, Tag},
    probe::{Hint, ProbeResult},
};

// "Spotify supports .mp3, .mp4, and .m4p files. It doesn’t support .mp4 files that contain video,
// or the iTunes lossless format (M4A)."
// https://community.spotify.com/t5/FAQs/Local-Files/ta-p/5186118
//
// There are some indications online that FLAC is supported, so check for this as well.
const SUPPORTED_FILE_EXTENSIONS: &[&str; 4] = &["mp3", "mp4", "m4p", "flac"];

/// How much of a file past its leading tags the scan may read. Symphonia's
/// probe looks for a format marker in the first MiB, and the duration comes
/// from the first audio frames (a Xing or VBRI header, or the bitrate of the
/// first 16 frames), so this leaves room for both. Without the bound, a file
/// whose audio Symphonia cannot find, such as a video, is searched frame by
/// frame to its end.
const READ_BUDGET: u64 = 2 * 1024 * 1024;

/// What a scan found in a file, with the size and modification time the file
/// had then, so later scans read it again only once it changes.
struct IndexedFile {
    len: u64,
    modified: SystemTime,
    uri: Option<SpotifyUri>,
}

/// The files scans have read, by path, shared by every scan in the process.
/// A player is created on every reconnect, and applications run the same
/// scan to list what is there, so a large folder is read once and then only
/// where it changes, instead of in full each time.
#[derive(Default)]
struct LocalFileIndex(HashMap<PathBuf, IndexedFile>);

static INDEX: LazyLock<Mutex<LocalFileIndex>> = LazyLock::new(Default::default);

/// How far a file's length may be from the one a playlist lists. The URI of a
/// file here holds its whole seconds, and Spotify's can be rounded up.
const DURATION_TOLERANCE: Duration = Duration::from_secs(1);

/// The artist, album and title of a `spotify:local:` URI as text: decoded, as
/// clients differ in what they percent-encode (`*` or `%2A`), and without the
/// blanks around them, which Spotify drops from a file's tags.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Names {
    artist: String,
    album_title: String,
    track_title: String,
}

impl Names {
    fn of(uri: &SpotifyUri) -> Option<(Self, Duration)> {
        let SpotifyUri::Local {
            artist,
            album_title,
            track_title,
            duration,
        } = uri
        else {
            return None;
        };
        let names = Self {
            artist: plain_text(artist),
            album_title: plain_text(album_title),
            track_title: plain_text(track_title),
        };
        Some((names, *duration))
    }
}

/// A part of a `spotify:local:` URI, decoded and trimmed.
fn plain_text(part: &str) -> String {
    // A raw `&` or `=` would split the part in two; it means itself here.
    let part = part.replace('&', "%26").replace('=', "%3D");
    let text: String = form_urlencoded::parse(part.as_bytes())
        .map(|(text, _)| text)
        .collect();
    trimmed(&text).to_owned()
}

/// `text` without the blanks around it, or the NULs that pad some tags.
fn trimmed(text: &str) -> &str {
    text.trim_matches(|c: char| c.is_whitespace() || c == '\0')
}

/// The local files the player can play, by the `spotify:local:` URI each
/// one is known by in a playlist.
#[derive(Default)]
pub struct LocalFileLookup {
    files: HashMap<SpotifyUri, PathBuf>,
    /// The URIs in `files` by their names, for a playlist entry none of them
    /// is written exactly like.
    names: HashMap<Names, Vec<SpotifyUri>>,
}

impl LocalFileLookup {
    fn insert(&mut self, uri: SpotifyUri, path: PathBuf) {
        if self.files.insert(uri.clone(), path).is_none() {
            if let Some((names, _)) = Names::of(&uri) {
                self.names.entry(names).or_default().push(uri);
            }
        }
    }

    /// The file a `spotify:local:` URI plays from: the one with that URI, or
    /// else the only one with the same artist, album and title that is at
    /// most a second longer or shorter. When several are, none is returned,
    /// rather than a guess.
    pub fn get(&self, uri: &SpotifyUri) -> Option<&Path> {
        self.files
            .get(uri)
            .or_else(|| match self.close_to(uri).as_slice() {
                [only] => self.files.get(*only),
                _ => None,
            })
            .map(PathBuf::as_path)
    }

    /// The URIs of the files with the names of `uri` and about its length.
    fn close_to(&self, uri: &SpotifyUri) -> Vec<&SpotifyUri> {
        let Some((names, duration)) = Names::of(uri) else {
            return Vec::new();
        };
        self.names
            .get(&names)
            .into_iter()
            .flatten()
            .filter(|found| {
                Names::of(found)
                    .is_some_and(|(_, found)| found.abs_diff(duration) <= DURATION_TOLERANCE)
            })
            .collect()
    }

    /// For the log: how the file closest to `uri` differs from it, or `None`
    /// when a file has exactly that URI or none comes close.
    pub(crate) fn difference(&self, uri: &SpotifyUri) -> Option<String> {
        if self.files.contains_key(uri) {
            return None;
        }

        let close = self.close_to(uri);
        if close.len() > 1 {
            return Some(format!(
                "{} files have the same artist, album and title and about the same length",
                close.len()
            ));
        }

        let (wanted, wanted_duration) = Names::of(uri)?;
        self.files
            .iter()
            .filter_map(|(found_uri, path)| {
                let (found, duration) = Names::of(found_uri)?;
                let title = found.track_title == wanted.track_title;
                let artist = found.artist == wanted.artist;
                let album = found.album_title == wanted.album_title;
                let length = duration.abs_diff(wanted_duration);
                // Something must tell the file is the song that was meant.
                let related = (title && !wanted.track_title.is_empty())
                    || (artist && album && !wanted.artist.is_empty() && length.is_zero());
                let score = (
                    u8::from(title) * 2 + u8::from(artist) + u8::from(album),
                    std::cmp::Reverse(length),
                );
                related.then_some((score, path, found_uri))
            })
            .max_by(|(a, path_a, _), (b, path_b, _)| a.cmp(b).then(path_b.cmp(path_a)))
            .map(|(_, path, found)| {
                format!("{} differs in {}", path.display(), differences(uri, found))
            })
    }

    /// Every file found, with its URI, in no particular order.
    pub fn iter(&self) -> impl Iterator<Item = (&SpotifyUri, &Path)> {
        self.files.iter().map(|(uri, path)| (uri, path.as_path()))
    }

    pub fn len(&self) -> usize {
        self.files.len()
    }

    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }
}

/// The parts in which two `spotify:local:` URIs differ, as they are written.
fn differences(listed: &SpotifyUri, file: &SpotifyUri) -> String {
    let (
        SpotifyUri::Local {
            artist,
            album_title,
            track_title,
            duration,
        },
        SpotifyUri::Local {
            artist: file_artist,
            album_title: file_album_title,
            track_title: file_track_title,
            duration: file_duration,
        },
    ) = (listed, file)
    else {
        return "type".to_owned();
    };

    let mut parts = Vec::new();
    for (name, listed, file) in [
        ("artist", artist, file_artist),
        ("album", album_title, file_album_title),
        ("title", track_title, file_track_title),
    ] {
        if listed != file {
            parts.push(format!("{name} (listed \"{listed}\", file \"{file}\")"));
        }
    }
    if duration != file_duration {
        parts.push(format!(
            "length (listed {} s, file {} s)",
            duration.as_secs(),
            file_duration.as_secs()
        ));
    }
    parts.join(", ")
}

/// Finds the playable files in `directories` and their subdirectories, as
/// the player does for [`PlayerConfig::local_file_directories`], so an
/// application can show what is there. The first scan reads each file's tags
/// and the start of its audio, so it blocks for as long as the disk takes;
/// later scans in the same process list the folders again and read only the
/// files added or changed since, by their size and modification time.
///
/// [`PlayerConfig::local_file_directories`]: crate::config::PlayerConfig::local_file_directories
pub fn create_local_file_lookup(directories: &[PathBuf]) -> LocalFileLookup {
    // Held for the whole scan, so scans that start together read each file
    // once between them.
    let mut index = INDEX.lock().unwrap_or_else(PoisonError::into_inner);
    index.scan(directories, get_uri_from_file)
}

impl LocalFileIndex {
    fn scan(
        &mut self,
        directories: &[PathBuf],
        mut read: impl FnMut(&Path, &str) -> Result<SpotifyUri, Error>,
    ) -> LocalFileLookup {
        let mut lookup = LocalFileLookup::default();
        let mut seen = HashSet::new();

        for path in directories {
            if !path.is_dir() {
                warn!(
                    "Ignoring local file source {}: not a directory",
                    path.display()
                );
                continue;
            }

            if let Err(e) = self.visit_dir(path, &mut seen, &mut lookup, &mut read) {
                warn!(
                    "Failed to load entries from local file source {}: {}",
                    path.display(),
                    e
                );
            }
        }

        // Forget the files gone from the folders just scanned.
        self.0.retain(|path, _| {
            seen.contains(path) || !directories.iter().any(|dir| path.starts_with(dir))
        });

        lookup
    }

    fn visit_dir(
        &mut self,
        dir: &Path,
        seen: &mut HashSet<PathBuf>,
        accumulator: &mut LocalFileLookup,
        read: &mut impl FnMut(&Path, &str) -> Result<SpotifyUri, Error>,
    ) -> io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            if path.is_dir() {
                self.visit_dir(&path, seen, accumulator, read)?;
            } else {
                let Some(file_extension) = path.extension().and_then(|e| e.to_str()) else {
                    continue;
                };

                let lowercase_extension = file_extension.to_lowercase();

                if SUPPORTED_FILE_EXTENSIONS.contains(&lowercase_extension.as_str()) {
                    seen.insert(path.clone());
                    if let Some(uri) = self.uri_of(&path, file_extension, read) {
                        accumulator.insert(uri, path);
                    }
                }
            }
        }

        Ok(())
    }

    /// The URI of the file at `path`, read from the file only when the index
    /// has nothing for it at its current size and modification time.
    fn uri_of(
        &mut self,
        path: &Path,
        file_extension: &str,
        read: &mut impl FnMut(&Path, &str) -> Result<SpotifyUri, Error>,
    ) -> Option<SpotifyUri> {
        let stamp = fs::metadata(path)
            .and_then(|metadata| Ok((metadata.len(), metadata.modified()?)))
            .ok();

        if let (Some((len, modified)), Some(indexed)) = (stamp, self.0.get(path)) {
            if indexed.len == len && indexed.modified == modified {
                return indexed.uri.clone();
            }
        }

        let uri = match read(path, file_extension) {
            Ok(uri) => Some(uri),
            Err(e) => {
                warn!(
                    "Failed to determine URI of local file {}: {}",
                    path.display(),
                    e
                );
                None
            }
        };

        match stamp {
            Some((len, modified)) => {
                self.0.insert(
                    path.to_path_buf(),
                    IndexedFile {
                        len,
                        modified,
                        uri: uri.clone(),
                    },
                );
            }
            // Without a modification time a change can't be told, so the
            // file is read on every scan.
            None => {
                self.0.remove(path);
            }
        }

        uri
    }
}

/// A file that fails reads once `limit` bytes have been read from it, so the
/// scan can never read a whole file. Seeking is free, as it reads nothing.
struct BoundedFile {
    file: File,
    len: u64,
    remaining: u64,
}

impl BoundedFile {
    fn open(path: &Path) -> io::Result<Self> {
        let mut file = File::open(path)?;
        let len = file.metadata()?.len();
        let tags = leading_tags_len(&mut file, len)?;
        file.seek(SeekFrom::Start(0))?;
        Ok(Self {
            file,
            len,
            remaining: tags.saturating_add(READ_BUDGET),
        })
    }
}

impl Read for BoundedFile {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.remaining == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "read the most a local file scan reads",
            ));
        }
        let len = buf
            .len()
            .min(usize::try_from(self.remaining).unwrap_or(usize::MAX));
        let read = self.file.read(&mut buf[..len])?;
        self.remaining -= read as u64;
        Ok(read)
    }
}

impl Seek for BoundedFile {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.file.seek(pos)
    }
}

impl MediaSource for BoundedFile {
    fn is_seekable(&self) -> bool {
        true
    }

    fn byte_len(&self) -> Option<u64> {
        Some(self.len)
    }
}

/// The length of the tags at the start of a file: ID3v2 tags, and a FLAC
/// stream's metadata blocks, which hold its Vorbis comments and pictures.
/// Cover art can make these megabytes long, and the scan reads all of them
/// for the title, artist and album, so they don't count towards
/// [`READ_BUDGET`]. Only the headers are read here, skipping each body.
fn leading_tags_len(file: &mut (impl Read + Seek), len: u64) -> io::Result<u64> {
    let mut pos = 0u64;
    let mut header = [0u8; 10];

    loop {
        file.seek(SeekFrom::Start(pos))?;
        if file.read_exact(&mut header).is_err() || &header[..3] != b"ID3" {
            break;
        }
        let size = header[6..10]
            .iter()
            .fold(0u64, |size, byte| (size << 7) | u64::from(byte & 0x7f));
        let footer = if header[5] & 0x10 != 0 { 10 } else { 0 };
        pos += 10 + size + footer;
    }

    file.seek(SeekFrom::Start(pos))?;
    let mut marker = [0u8; 4];
    if file.read_exact(&mut marker).is_ok() && &marker == b"fLaC" {
        pos += 4;
        loop {
            let mut block = [0u8; 4];
            file.seek(SeekFrom::Start(pos))?;
            if file.read_exact(&mut block).is_err() {
                break;
            }
            pos += 4 + u64::from(u32::from_be_bytes([0, block[1], block[2], block[3]]));
            if block[0] & 0x80 != 0 || pos >= len {
                break;
            }
        }
    }

    Ok(pos.min(len))
}

fn get_uri_from_file(audio_path: &Path, file_extension: &str) -> Result<SpotifyUri, Error> {
    let file_name = audio_path
        .file_stem()
        .map(|name| name.to_string_lossy())
        .unwrap_or_default();
    uri_from_source(
        Box::new(BoundedFile::open(audio_path)?),
        file_extension,
        &file_name,
    )
}

/// The URI of the file `src` reads, named `file_name` without its extension.
fn uri_from_source(
    src: Box<dyn MediaSource>,
    file_extension: &str,
    file_name: &str,
) -> Result<SpotifyUri, Error> {
    let mss = MediaSourceStream::new(src, Default::default());

    let mut hint = Hint::new();
    hint.with_extension(file_extension);

    let meta_opts: MetadataOptions = Default::default();
    let fmt_opts: FormatOptions = Default::default();

    let mut probed = symphonia::default::get_probe()
        .format(&hint, mss, &fmt_opts, &meta_opts)
        .map_err(|_| Error::internal("Failed to probe file"))?;

    let mut artist: Option<String> = None;
    let mut album_title: Option<String> = None;
    let mut track_title: Option<String> = None;

    fn get_tags(probed: &mut ProbeResult) -> Option<Vec<Tag>> {
        let metadata = symphonia_util::get_latest_metadata(probed)?;
        let metadata_rev = metadata.current()?;
        Some(metadata_rev.tags().to_vec())
    }

    for tag in get_tags(&mut probed).unwrap_or_default() {
        if let Some(std_key) = tag.std_key {
            match std_key {
                StandardTagKey::Album => {
                    album_title.replace(tag.value.to_string());
                }
                StandardTagKey::Artist => {
                    artist.replace(tag.value.to_string());
                }
                StandardTagKey::TrackTitle => {
                    track_title.replace(tag.value.to_string());
                }
                _ => {
                    continue;
                }
            }
        }
    }

    // Spotify lists a file without a title under its file name.
    if track_title
        .as_deref()
        .is_none_or(|title| trimmed(title).is_empty())
    {
        track_title = Some(file_name.to_owned());
    }

    let first_track = probed
        .format
        .default_track()
        .ok_or(Error::internal("Failed to find an audio track"))?;

    let time_base = first_track
        .codec_params
        .time_base
        .ok_or(Error::internal("Failed to calculate track duration"))?;

    let num_frames = first_track
        .codec_params
        .n_frames
        .ok_or(Error::internal("Failed to calculate track duration"))?;

    let time = time_base.calc_time(num_frames);

    fn format_uri_part(input: Option<String>) -> String {
        input
            .map(|s| {
                let bytes = s.into_bytes();
                let encoded = form_urlencoded::byte_serialize(bytes.as_slice());
                encoded.collect::<String>()
            })
            .unwrap_or("".to_owned())
    }

    Ok(SpotifyUri::Local {
        artist: format_uri_part(artist),
        album_title: format_uri_part(album_title),
        track_title: format_uri_part(track_title),
        duration: Duration::from_secs(time.seconds),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        cell::RefCell,
        sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        },
    };

    /// A folder of its own under the system's temporary directory, removed
    /// when the test ends.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let path = std::env::temp_dir().join(format!(
                "librespot-local-file-{}-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed),
                name
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn local(title: &str, seconds: u64) -> SpotifyUri {
        SpotifyUri::Local {
            artist: String::new(),
            album_title: String::new(),
            track_title: title.to_owned(),
            duration: Duration::from_secs(seconds),
        }
    }

    /// Reads a stand-in "file": its contents are the track title, and its
    /// length the duration, so a test can tell which version was read.
    fn fake_read(path: &Path, _: &str) -> Result<SpotifyUri, Error> {
        let contents = fs::read_to_string(path)?;
        Ok(local(contents.trim(), contents.len() as u64))
    }

    #[test]
    fn a_second_scan_reads_only_what_changed() {
        let folder = Folder::new("rescan");
        let sub = folder.0.join("album");
        fs::create_dir_all(&sub).unwrap();
        fs::write(folder.0.join("one.mp3"), "one").unwrap();
        fs::write(sub.join("two.flac"), "two").unwrap();
        fs::write(folder.0.join("cover.jpg"), "not audio").unwrap();

        let reads = RefCell::new(Vec::new());
        let read = |path: &Path, extension: &str| {
            reads.borrow_mut().push(path.to_path_buf());
            fake_read(path, extension)
        };
        let dirs = [folder.0.clone()];
        let mut index = LocalFileIndex::default();

        let lookup = index.scan(&dirs, read);
        assert_eq!(lookup.len(), 2);
        assert_eq!(reads.borrow().len(), 2);

        // Nothing changed: nothing is read, and the lookup is the same.
        reads.borrow_mut().clear();
        let lookup = index.scan(&dirs, read);
        assert!(reads.borrow().is_empty());
        assert_eq!(
            lookup.get(&local("one", 3)),
            Some(folder.0.join("one.mp3").as_path())
        );
        assert_eq!(
            lookup.get(&local("two", 3)),
            Some(sub.join("two.flac").as_path())
        );

        // An added file and a changed one are read; the others are not.
        fs::write(sub.join("three.mp3"), "three").unwrap();
        fs::write(folder.0.join("one.mp3"), "one, retagged").unwrap();
        reads.borrow_mut().clear();
        let lookup = index.scan(&dirs, read);
        let mut read_now = reads.borrow().clone();
        read_now.sort();
        assert_eq!(
            read_now,
            vec![sub.join("three.mp3"), folder.0.join("one.mp3")]
        );
        assert_eq!(lookup.len(), 3);
        assert_eq!(lookup.get(&local("one", 3)), None);
        assert!(lookup.get(&local("one, retagged", 13)).is_some());
        assert!(lookup.get(&local("three", 5)).is_some());

        // A removed file leaves the lookup and the index.
        fs::remove_file(sub.join("two.flac")).unwrap();
        reads.borrow_mut().clear();
        let lookup = index.scan(&dirs, read);
        assert!(reads.borrow().is_empty());
        assert_eq!(lookup.len(), 2);
        assert_eq!(lookup.get(&local("two", 3)), None);
        assert!(!index.0.contains_key(&sub.join("two.flac")));

        // Retagged to a title of the same length: only the modification
        // time tells, and it is enough.
        let three = sub.join("three.mp3");
        fs::write(&three, "tree!").unwrap();
        let file = File::options().write(true).open(&three).unwrap();
        file.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000))
            .unwrap();
        reads.borrow_mut().clear();
        let lookup = index.scan(&dirs, read);
        assert_eq!(*reads.borrow(), vec![three]);
        assert_eq!(lookup.get(&local("three", 5)), None);
        assert!(lookup.get(&local("tree!", 5)).is_some());
    }

    #[test]
    fn a_file_that_cannot_be_read_is_not_read_again_until_it_changes() {
        let folder = Folder::new("unreadable");
        fs::write(folder.0.join("broken.mp3"), "broken").unwrap();
        let reads = AtomicUsize::new(0);
        let read = |_: &Path, _: &str| -> Result<SpotifyUri, Error> {
            reads.fetch_add(1, Ordering::Relaxed);
            Err(Error::internal("Failed to probe file"))
        };
        let dirs = [folder.0.clone()];
        let mut index = LocalFileIndex::default();

        assert!(index.scan(&dirs, read).is_empty());
        assert!(index.scan(&dirs, read).is_empty());
        assert_eq!(reads.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn another_folder_keeps_its_files_indexed() {
        let first = Folder::new("first");
        let second = Folder::new("second");
        fs::write(first.0.join("a.mp3"), "a").unwrap();
        fs::write(second.0.join("b.mp3"), "b").unwrap();
        let reads = AtomicUsize::new(0);
        let read = |path: &Path, extension: &str| {
            reads.fetch_add(1, Ordering::Relaxed);
            fake_read(path, extension)
        };
        let mut index = LocalFileIndex::default();

        index.scan(std::slice::from_ref(&first.0), read);
        index.scan(std::slice::from_ref(&second.0), read);
        let lookup = index.scan(&[first.0.clone(), second.0.clone()], read);
        assert_eq!(lookup.len(), 2);
        assert_eq!(reads.load(Ordering::Relaxed), 2);
    }

    /// An ID3v2.3 tag with a title, artist and album, and `padding` zero
    /// bytes after the frames, standing in for cover art.
    fn id3v2(title: &str, artist: &str, album: &str, padding: usize) -> Vec<u8> {
        let mut frames = Vec::new();
        for (id, text) in [(b"TIT2", title), (b"TPE1", artist), (b"TALB", album)] {
            frames.extend_from_slice(id);
            frames.extend_from_slice(&(text.len() as u32 + 1).to_be_bytes());
            frames.extend_from_slice(&[0, 0, 0]);
            frames.extend_from_slice(text.as_bytes());
        }
        frames.resize(frames.len() + padding, 0);
        let size = frames.len() as u32;
        let mut tag = b"ID3\x03\x00\x00".to_vec();
        tag.extend((0..4).rev().map(|i| ((size >> (7 * i)) & 0x7f) as u8));
        tag.extend(frames);
        tag
    }

    /// `frames` MPEG-1 Layer III frames at 128 kb/s and 44.1 kHz, with no
    /// Xing or VBRI header, so the duration comes from the bitrate.
    fn cbr_mp3(frames: usize) -> Vec<u8> {
        const FRAME_LEN: usize = 417;
        let mut frame = vec![0u8; FRAME_LEN];
        frame[..4].copy_from_slice(&[0xff, 0xfb, 0x90, 0x04]);
        frame.repeat(frames)
    }

    /// A [`BoundedFile`] that adds up the bytes read from it.
    struct Counted(BoundedFile, Arc<AtomicUsize>);

    impl Read for Counted {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            let read = self.0.read(buf)?;
            self.1.fetch_add(read, Ordering::Relaxed);
            Ok(read)
        }
    }

    impl Seek for Counted {
        fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
            self.0.seek(pos)
        }
    }

    impl MediaSource for Counted {
        fn is_seekable(&self) -> bool {
            true
        }

        fn byte_len(&self) -> Option<u64> {
            self.0.byte_len()
        }
    }

    /// The URI read from `path` as a scan reads it, and how many bytes that took.
    fn read_counted(path: &Path, extension: &str) -> (Result<SpotifyUri, Error>, usize) {
        let read = Arc::new(AtomicUsize::new(0));
        let source = Counted(BoundedFile::open(path).unwrap(), Arc::clone(&read));
        let name = path.file_stem().unwrap().to_string_lossy();
        let uri = uri_from_source(Box::new(source), extension, &name);
        (uri, read.load(Ordering::Relaxed))
    }

    #[test]
    fn the_duration_of_an_mp3_without_a_xing_header_comes_from_its_first_frames() {
        let folder = Folder::new("cbr");
        let path = folder.0.join("song.mp3");
        // 23,000 frames of 1,152 samples at 44.1 kHz: ten minutes and a bit,
        // about 9.6 MB, after a tag carrying 3 MB of "artwork".
        let mut bytes = id3v2("Song", "Artist", "Album", 3 * 1024 * 1024);
        bytes.extend(cbr_mp3(23_000));
        fs::write(&path, &bytes).unwrap();

        let (uri, read) = read_counted(&path, "mp3");
        assert_eq!(
            uri.unwrap(),
            SpotifyUri::Local {
                artist: "Artist".into(),
                album_title: "Album".into(),
                track_title: "Song".into(),
                duration: Duration::from_secs(600),
            }
        );
        let audio = bytes.len() - 3 * 1024 * 1024;
        assert!(
            read < 3 * 1024 * 1024 + 256 * 1024,
            "read {read} bytes of a file with {audio} bytes of audio"
        );
    }

    #[test]
    fn a_file_with_no_audio_symphonia_reads_is_not_read_to_its_end() {
        let folder = Folder::new("video");
        let path = folder.0.join("video.mp4");
        // Noise full of false MP3 sync words, as in a video's data, which
        // Symphonia would otherwise search frame by frame to the end.
        let mut state = 0x1234_5678u32;
        let mut bytes = Vec::with_capacity(16 * 1024 * 1024);
        while bytes.len() < 16 * 1024 * 1024 {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            bytes.extend_from_slice(&state.to_le_bytes());
            if bytes.len() % 1000 == 0 {
                bytes.extend_from_slice(&[0xff, 0xfb, 0x90, 0x04]);
            }
        }
        fs::write(&path, &bytes).unwrap();

        let (uri, read) = read_counted(&path, "mp4");
        assert!(uri.is_err());
        assert!(read as u64 <= READ_BUDGET, "read {read} bytes");
    }

    fn uri(uri: &str) -> SpotifyUri {
        SpotifyUri::from_uri(uri).unwrap()
    }

    fn lookup(files: &[(&str, &str)]) -> LocalFileLookup {
        let mut lookup = LocalFileLookup::default();
        for (file, path) in files {
            lookup.insert(uri(file), PathBuf::from(path));
        }
        lookup
    }

    #[test]
    fn a_length_rounded_up_a_blank_and_an_escaped_asterisk_still_match() {
        let lookup = lookup(&[
            ("spotify:local:Artist:Album:Song:99", "song.mp3"),
            (
                "spotify:local:Artist:Album:Choir+Sample+:30",
                "choir sample.mp3",
            ),
            ("spotify:local:Artist:Album:S***+%7E:40", "stars.mp3"),
        ]);
        for (listed, path) in [
            ("spotify:local:Artist:Album:Song:100", "song.mp3"),
            ("spotify:local:Artist:Album:Song:98", "song.mp3"),
            (
                "spotify:local:Artist:Album:Choir+Sample:30",
                "choir sample.mp3",
            ),
            (
                "spotify:local:Artist:Album:Choir%20Sample:31",
                "choir sample.mp3",
            ),
            ("spotify:local:Artist:Album:S%2A%2a%2A+~:40", "stars.mp3"),
        ] {
            assert_eq!(lookup.get(&uri(listed)), Some(Path::new(path)), "{listed}");
        }
        for listed in [
            "spotify:local:Artist:Album:Song:101",
            "spotify:local:Artist:Album:Song:97",
            "spotify:local::Album:Song:99",
            "spotify:local:Artist::Song:99",
            "spotify:local:Artist:Album:song:99",
            "spotify:local:Artist:Album:S:40",
        ] {
            assert_eq!(lookup.get(&uri(listed)), None, "{listed}");
        }
        // A raw `&` or `=` is part of a name, not a separator.
        assert_eq!(plain_text("Fred+V+&+Grafix=1"), "Fred V & Grafix=1");
        assert_eq!(plain_text("=a&b"), "=a&b");
    }

    #[test]
    fn an_exact_match_wins_and_several_close_ones_match_nothing() {
        let lookup = lookup(&[
            ("spotify:local:Artist:Album:Song:99", "a.mp3"),
            ("spotify:local:Artist:Album:Song:100", "b.mp3"),
            ("spotify:local:Artist:Album:Song+:100", "c.mp3"),
            ("spotify:local:Artist:Album:Song:102", "d.mp3"),
        ]);
        for (listed, path) in [
            ("spotify:local:Artist:Album:Song:99", "a.mp3"),
            ("spotify:local:Artist:Album:Song:100", "b.mp3"),
            ("spotify:local:Artist:Album:Song+:100", "c.mp3"),
            ("spotify:local:Artist:Album:Song:98", "a.mp3"),
            ("spotify:local:Artist:Album:Song:103", "d.mp3"),
        ] {
            assert_eq!(lookup.get(&uri(listed)), Some(Path::new(path)), "{listed}");
            assert_eq!(
                lookup.difference(&uri(listed)).is_none(),
                lookup.files.contains_key(&uri(listed)),
                "{listed}"
            );
        }
        let between = uri("spotify:local:Artist:Album:Song:101");
        assert_eq!(lookup.get(&between), None);
        assert!(lookup.difference(&between).unwrap().starts_with("3 files"));
    }

    #[test]
    fn the_log_names_the_parts_in_which_the_closest_file_differs() {
        let lookup = lookup(&[
            ("spotify:local:Artist:Album:Song:99", "song.mp3"),
            ("spotify:local:Artist:Other:Song:140", "live.mp3"),
        ]);
        assert_eq!(
            lookup
                .difference(&uri("spotify:local:Artist:Album:Song:120"))
                .as_deref(),
            Some("song.mp3 differs in length (listed 120 s, file 99 s)")
        );
        assert_eq!(
            lookup
                .difference(&uri("spotify:local:Artist:Album:Song+(Mix):99"))
                .as_deref(),
            Some("song.mp3 differs in title (listed \"Song+(Mix)\", file \"Song\")")
        );
        assert_eq!(
            lookup.difference(&uri("spotify:local:Nobody:None:Nothing:99")),
            None
        );
    }

    #[test]
    fn a_file_without_a_title_goes_by_its_file_name() {
        let folder = Folder::new("untagged");
        let name = "Drast - Berlin [qCm17XffCV8]";
        let listed = "spotify:local:::Drast+-+Berlin+%5BqCm17XffCV8%5D:26";
        // No tags at all, and a tag whose fields are empty.
        for (extension, mut bytes) in [("mp3", Vec::new()), ("MP3", id3v2("", "", "", 0))] {
            let path = folder.0.join(name).with_extension(extension);
            bytes.extend(cbr_mp3(1_000));
            fs::write(&path, bytes).unwrap();
            assert_eq!(get_uri_from_file(&path, extension).unwrap(), uri(listed));
            fs::remove_file(path).unwrap();
        }
    }

    #[test]
    fn leading_tags_are_measured_from_their_headers() {
        let tag = id3v2("t", "a", "b", 5000);
        let mut flac = b"fLaC".to_vec();
        // STREAMINFO (34 bytes), then a last PICTURE block of 100,000 bytes.
        flac.extend_from_slice(&[0x00, 0, 0, 34]);
        flac.extend(vec![0; 34]);
        flac.extend_from_slice(&[0x86, 0x01, 0x86, 0xa0]);
        flac.extend(vec![0; 100_000]);
        let tags = (tag.len() + flac.len()) as u64;
        let mut bytes = tag;
        bytes.extend(flac);
        bytes.extend(vec![0xff; 4096]);

        let len = bytes.len() as u64;
        let mut cursor = io::Cursor::new(bytes);
        assert_eq!(leading_tags_len(&mut cursor, len).unwrap(), tags);

        let mut plain = io::Cursor::new(cbr_mp3(4));
        assert_eq!(leading_tags_len(&mut plain, 4 * 417).unwrap(), 0);
    }
}
