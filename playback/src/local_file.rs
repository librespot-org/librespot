use crate::symphonia_util;
use librespot_core::{Error, SpotifyUri};
use std::{
    collections::{HashMap, HashSet},
    fs,
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    path::{self, Path, PathBuf},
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

#[derive(Default)]
pub struct LocalFileLookup(HashMap<SpotifyUri, PathBuf>);

impl LocalFileLookup {
    pub fn get(&self, uri: &SpotifyUri) -> Option<&Path> {
        self.0.get(uri).map(PathBuf::as_path)
    }
}

/// Finds the playable files in `directories` and their subdirectories. The
/// first scan reads each file's tags and the start of its audio; later scans
/// in the same process list the folders again and read only the files added
/// or changed since, by their size and modification time.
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
        let mut lookup = LocalFileLookup(HashMap::new());
        let mut seen = HashSet::new();
        let mut scanned = Vec::new();

        for path in directories {
            // The index outlives this scan, and a relative path names another
            // file once the working directory changes.
            let path = match path::absolute(path) {
                Ok(path) => path,
                Err(e) => {
                    warn!("Ignoring local file source {}: {}", path.display(), e);
                    continue;
                }
            };

            scanned.push(path.clone());

            if !path.is_dir() {
                warn!(
                    "Ignoring local file source {}: not a directory",
                    path.display()
                );
                continue;
            }

            if let Err(e) = self.visit_dir(&path, &mut seen, &mut lookup, &mut read) {
                warn!(
                    "Failed to load entries from local file source {}: {}",
                    path.display(),
                    e
                );
            }
        }

        self.forget_missing(&seen, &scanned);

        lookup
    }

    /// Forgets the files gone from the folders just scanned. A folder that
    /// could not be listed to its end leaves files unseen that are still
    /// there, so only those known to be gone are dropped.
    fn forget_missing(&mut self, seen: &HashSet<PathBuf>, scanned: &[PathBuf]) {
        self.0.retain(|path, _| {
            seen.contains(path)
                || !scanned.iter().any(|dir| path.starts_with(dir))
                || path.try_exists().unwrap_or(true)
        });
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
                        accumulator.0.insert(uri, path);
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

        let mut unreadable = false;
        let uri = match read(path, file_extension) {
            Ok(uri) => Some(uri),
            Err(e) => {
                // The file could not be opened, for want of permission for
                // example. That can pass without changing the file's size or
                // modification time, unlike contents that fail to probe.
                unreadable = e.error.is::<io::Error>();
                warn!(
                    "Failed to determine URI of local file {}: {}",
                    path.display(),
                    e
                );
                None
            }
        };

        match stamp {
            Some((len, modified)) if !unreadable => {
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
            // file is read on every scan, as is one that can't be opened.
            _ => {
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
    uri_from_source(Box::new(BoundedFile::open(audio_path)?), file_extension)
}

fn uri_from_source(src: Box<dyn MediaSource>, file_extension: &str) -> Result<SpotifyUri, Error> {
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

    for tag in get_tags(&mut probed).ok_or(Error::internal("Failed to probe audio tags"))? {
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
        assert_eq!(lookup.0.len(), 2);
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
        assert_eq!(lookup.0.len(), 3);
        assert_eq!(lookup.get(&local("one", 3)), None);
        assert!(lookup.get(&local("one, retagged", 13)).is_some());
        assert!(lookup.get(&local("three", 5)).is_some());

        // A removed file leaves the lookup and the index.
        fs::remove_file(sub.join("two.flac")).unwrap();
        reads.borrow_mut().clear();
        let lookup = index.scan(&dirs, read);
        assert!(reads.borrow().is_empty());
        assert_eq!(lookup.0.len(), 2);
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

        assert!(index.scan(&dirs, read).0.is_empty());
        assert!(index.scan(&dirs, read).0.is_empty());
        assert_eq!(reads.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn a_file_that_cannot_be_opened_is_tried_again() {
        let folder = Folder::new("denied");
        let path = folder.0.join("song.mp3");
        fs::write(&path, "song").unwrap();
        let dirs = [folder.0.clone()];
        let mut index = LocalFileIndex::default();

        // The error `BoundedFile::open` ends in. The file itself stays the
        // same when its permissions are restored.
        let denied = |_: &Path, _: &str| -> Result<SpotifyUri, Error> {
            Err(io::Error::from(io::ErrorKind::PermissionDenied).into())
        };
        assert!(index.scan(&dirs, denied).0.is_empty());
        let lookup = index.scan(&dirs, fake_read);
        assert_eq!(lookup.get(&local("song", 4)), Some(path.as_path()));
    }

    #[test]
    fn opening_a_missing_file_is_an_io_error() {
        let folder = Folder::new("missing");
        let error = get_uri_from_file(&folder.0.join("gone.mp3"), "mp3").unwrap_err();
        assert!(error.error.is::<io::Error>());
    }

    #[test]
    fn a_relative_folder_is_indexed_by_absolute_path() {
        // In the working directory, which the test can't change as other
        // tests share it.
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let relative = PathBuf::from(format!(
            "librespot-local-file-relative-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&relative).unwrap();
        let folder = Folder(path::absolute(&relative).unwrap());
        fs::write(folder.0.join("song.mp3"), "song").unwrap();
        let mut index = LocalFileIndex::default();

        let lookup = index.scan(std::slice::from_ref(&relative), fake_read);
        let song = folder.0.join("song.mp3");
        assert_eq!(lookup.get(&local("song", 4)), Some(song.as_path()));
        assert!(index.0.keys().all(|path| path.is_absolute()));

        // Pruning finds the entries by the same absolute path.
        fs::remove_file(&song).unwrap();
        index.scan(&[relative], fake_read);
        assert!(index.0.is_empty());
    }

    #[test]
    fn a_file_the_walk_did_not_reach_stays_indexed_while_it_exists() {
        let folder = Folder::new("partial");
        let kept = folder.0.join("kept.mp3");
        let gone = folder.0.join("gone.mp3");
        fs::write(&kept, "kept").unwrap();
        fs::write(&gone, "gone").unwrap();
        let mut index = LocalFileIndex::default();
        index.scan(std::slice::from_ref(&folder.0), fake_read);
        assert_eq!(index.0.len(), 2);

        // A walk that ended before it reached either file.
        fs::remove_file(&gone).unwrap();
        index.forget_missing(&HashSet::new(), std::slice::from_ref(&folder.0));
        assert_eq!(index.0.keys().collect::<Vec<_>>(), vec![&kept]);
    }

    #[test]
    fn a_removed_folder_leaves_the_index() {
        let folder = Folder::new("removed");
        let music = folder.0.join("music");
        fs::create_dir_all(&music).unwrap();
        fs::write(music.join("song.mp3"), "song").unwrap();
        let mut index = LocalFileIndex::default();
        index.scan(std::slice::from_ref(&music), fake_read);
        assert_eq!(index.0.len(), 1);

        fs::remove_dir_all(&music).unwrap();
        index.scan(&[music], fake_read);
        assert!(index.0.is_empty());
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
        assert_eq!(lookup.0.len(), 2);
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
        let uri = uri_from_source(Box::new(source), extension);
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
