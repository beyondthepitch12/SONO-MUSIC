//! Integration-style tests for the import pipeline.
//!
//! They use real files in a temporary directory and a real SQLite database: a
//! generated WAV with tags written by `lofty`, a corrupt MP3, and a text file.
//! No mocks — the point is to prove the actual read/write path works.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use lofty::config::WriteOptions;
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::picture::{MimeType, Picture, PictureType};
use lofty::tag::{Accessor, ItemKey, Tag, TagType};

use super::import::{
    cancel_after_discovering, cancel_at_root, clear_test_hooks, fail_traversal_under, import_paths,
};
use super::metadata::{self, MetadataError};
use crate::models::{ImportPhase, ImportProgress, TrackQuery};
use crate::storage::library_repo;
use crate::storage::Storage;

const SAMPLE_RATE: u32 = 8000;
const FRAMES_PER_SECOND: u32 = SAMPLE_RATE;

/// 1x1 transparent PNG, enough for the magic-byte sniffing and ID3 storage.
const PNG_BYTES: &[u8] = &[
    0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, b'I', b'H', b'D', b'R',
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4,
    0x89, 0x00, 0x00, 0x00, 0x0A, b'I', b'D', b'A', b'T', 0x78, 0x9C, 0x63, 0x00, 0x01, 0x00, 0x00,
    0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, b'I', b'E', b'N', b'D', 0xAE,
    0x42, 0x60, 0x82,
];

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        use std::sync::atomic::{AtomicU32, Ordering};
        static COUNTER: AtomicU32 = AtomicU32::new(0);

        let unique = COUNTER.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!(
            "sono-import-{label}-{}-{unique}",
            std::process::id()
        ));
        std::fs::create_dir_all(&path).expect("create temp directory");
        Self { path }
    }

    fn join(&self, name: &str) -> PathBuf {
        self.path.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

/// Writes a valid 16-bit mono PCM WAV file of `seconds` duration.
fn write_wav(path: &Path, seconds: u32) -> std::io::Result<()> {
    let bits_per_sample: u16 = 16;
    let channels: u16 = 1;
    let block_align = channels * bits_per_sample / 8;
    let byte_rate = SAMPLE_RATE * u32::from(block_align);
    let data_length = FRAMES_PER_SECOND * seconds * u32::from(block_align);

    let mut bytes = Vec::with_capacity(44 + data_length as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_length).to_le_bytes());
    bytes.extend_from_slice(b"WAVE");
    bytes.extend_from_slice(b"fmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&channels.to_le_bytes());
    bytes.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    bytes.extend_from_slice(&byte_rate.to_le_bytes());
    bytes.extend_from_slice(&block_align.to_le_bytes());
    bytes.extend_from_slice(&bits_per_sample.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_length.to_le_bytes());
    bytes.resize(44 + data_length as usize, 0);

    std::fs::write(path, bytes)
}

/// Writes an ID3v2 tag with cover art into an existing WAV file.
fn tag_wav(path: &Path, with_artwork: bool) {
    let mut tagged = lofty::read_from_path(path).expect("read wav for tagging");
    let mut tag = Tag::new(TagType::Id3v2);
    tag.set_title("Midnight Drive".to_owned());
    tag.set_artist("Nova Lane".to_owned());
    tag.set_album("Night Signals".to_owned());
    tag.set_genre("Synthwave".to_owned());
    tag.set_track(3);
    tag.set_disk(1);
    tag.set_year(2021);
    tag.insert_text(ItemKey::AlbumArtist, "Nova Lane".to_owned());

    if with_artwork {
        tag.push_picture(Picture::new_unchecked(
            PictureType::CoverFront,
            Some(MimeType::Png),
            None,
            PNG_BYTES.to_vec(),
        ));
    }

    tagged.insert_tag(tag);
    tagged
        .save_to_path(path, WriteOptions::default())
        .expect("write id3v2 tag");
}

fn tagged_wav(directory: &TempDir, name: &str) -> PathBuf {
    let path = directory.join(name);
    write_wav(&path, 1).expect("write wav");
    tag_wav(&path, true);
    path
}

fn tagged_wav_at(path: &Path) -> PathBuf {
    write_wav(path, 1).expect("write wav");
    tag_wav(path, true);
    path.to_path_buf()
}

fn untagged_wav(directory: &TempDir, name: &str) -> PathBuf {
    let path = directory.join(name);
    write_wav(&path, 1).expect("write wav");
    path
}

fn storage_with_artwork(directory: &TempDir) -> Storage {
    Storage::open_in_memory_with_artwork(directory.join("artwork")).expect("open storage")
}

fn import(
    storage: &Storage,
    roots: &[PathBuf],
) -> (crate::models::ImportSummary, Vec<ImportProgress>) {
    let mut events: Vec<ImportProgress> = Vec::new();
    let cancel = AtomicBool::new(false);
    let summary = import_paths(
        storage.connection(),
        storage.artwork_dir(),
        roots,
        &cancel,
        &mut |progress| events.push(progress),
    )
    .expect("import runs");
    (summary, events)
}

fn folder_by_path(storage: &Storage, path: &Path) -> crate::models::LibraryFolder {
    let path = path.display().to_string();
    library_repo::list_folders(storage.connection())
        .expect("list folders")
        .into_iter()
        .find(|folder| folder.path == path)
        .expect("folder is remembered")
}

fn all_tracks(storage: &Storage) -> Vec<crate::models::Track> {
    library_repo::list_tracks(storage.connection(), &TrackQuery::default())
        .expect("list tracks")
        .0
}

#[test]
fn reads_tags_and_audio_properties_from_a_real_file() {
    let directory = TempDir::new("metadata");
    let path = tagged_wav(&directory, "midnight-drive.wav");

    let metadata = metadata::read_metadata(&path).expect("read metadata");

    assert_eq!(metadata.title.as_deref(), Some("Midnight Drive"));
    assert_eq!(metadata.artist.as_deref(), Some("Nova Lane"));
    assert_eq!(metadata.album.as_deref(), Some("Night Signals"));
    assert_eq!(metadata.album_artist.as_deref(), Some("Nova Lane"));
    assert_eq!(metadata.genre.as_deref(), Some("Synthwave"));
    assert_eq!(metadata.track_number, Some(3));
    assert_eq!(metadata.disc_number, Some(1));
    assert_eq!(metadata.release_year, Some(2021));
    assert_eq!(metadata.format.as_deref(), Some("WAV"));
    assert_eq!(metadata.sample_rate_hz, Some(i64::from(SAMPLE_RATE)));
    let duration = metadata.duration_ms.expect("duration");
    assert!(
        (900..=1100).contains(&duration),
        "unexpected duration: {duration}"
    );

    let artwork = metadata.artwork.expect("embedded artwork");
    assert_eq!(artwork.mime, "image/png");
    assert_eq!(artwork.bytes, PNG_BYTES);
}

#[test]
fn missing_tags_are_none_and_the_title_falls_back_to_the_file_name() {
    let directory = TempDir::new("no-tags");
    let path = untagged_wav(&directory, "field-recording.wav");

    let metadata = metadata::read_metadata(&path).expect("read metadata");

    assert!(metadata.title.is_none());
    assert!(metadata.artist.is_none());
    assert!(metadata.album.is_none());
    assert!(metadata.release_year.is_none());
    assert!(metadata.artwork.is_none());
    assert_eq!(metadata.format.as_deref(), Some("WAV"));
    assert_eq!(metadata::fallback_title(&path), "field-recording");
}

#[test]
fn unsupported_and_unreadable_files_are_reported_as_errors() {
    let directory = TempDir::new("errors");

    let text = directory.join("notes.txt");
    std::fs::write(&text, b"not audio").expect("write text file");
    assert!(matches!(
        metadata::read_metadata(&text),
        Err(MetadataError::UnsupportedFormat)
    ));

    let broken = directory.join("broken.mp3");
    std::fs::write(&broken, b"this is not an mp3").expect("write broken file");
    assert!(matches!(
        metadata::read_metadata(&broken),
        Err(MetadataError::Unreadable(_))
    ));
}

#[test]
fn importing_a_folder_stores_tracks_and_metadata() {
    let directory = TempDir::new("import");
    let music = TempDir::new("import-music");
    let path = tagged_wav(&music, "midnight-drive.wav");
    std::fs::write(music.join("cover.jpg"), b"\xff\xd8\xff").expect("write ignored file");

    let storage = storage_with_artwork(&directory);
    let (summary, events) = import(&storage, std::slice::from_ref(&music.path));

    assert_eq!(summary.discovered, 1);
    assert_eq!(summary.imported, 1);
    assert_eq!(summary.failed, 0);
    assert_eq!(
        summary.ignored, 1,
        "non-audio files are counted, not imported"
    );
    assert!(!summary.cancelled);
    assert!(
        events
            .iter()
            .any(|event| event.phase == ImportPhase::Scanning),
        "discovery reports a scanning phase"
    );
    assert!(
        events
            .iter()
            .any(|event| event.phase == ImportPhase::Finishing),
        "the import reports completion"
    );

    let tracks = all_tracks(&storage);
    assert_eq!(tracks.len(), 1);
    let track = &tracks[0];
    assert_eq!(track.title, "Midnight Drive");
    assert_eq!(track.artist_name.as_deref(), Some("Nova Lane"));
    assert_eq!(track.album_title.as_deref(), Some("Night Signals"));
    assert_eq!(track.release_year, Some(2021));
    assert_eq!(track.format.as_deref(), Some("WAV"));
    assert!(track.has_artwork);
    assert_eq!(track.artwork_mime.as_deref(), Some("image/png"));
    assert!(!track.is_missing);
    assert_eq!(track.file_path, path.display().to_string());

    let artwork_files: Vec<_> = std::fs::read_dir(storage.artwork_dir())
        .expect("read artwork dir")
        .filter_map(Result::ok)
        .collect();
    assert_eq!(artwork_files.len(), 1, "artwork is written once");
}

#[test]
fn reimporting_an_unchanged_file_is_skipped() {
    let directory = TempDir::new("skip");
    let music = TempDir::new("skip-music");
    tagged_wav(&music, "track.wav");

    let storage = storage_with_artwork(&directory);
    import(&storage, std::slice::from_ref(&music.path));
    let (summary, _) = import(&storage, std::slice::from_ref(&music.path));

    assert_eq!(summary.imported, 0);
    assert_eq!(summary.skipped, 1);
    assert_eq!(all_tracks(&storage).len(), 1, "no duplicate rows");
}

#[test]
fn selecting_the_same_file_twice_imports_it_once() {
    let directory = TempDir::new("duplicate");
    let music = TempDir::new("duplicate-music");
    let file = tagged_wav(&music, "track.wav");

    let storage = storage_with_artwork(&directory);
    let (summary, _) = import(&storage, &[file.clone(), file.clone()]);

    assert_eq!(summary.discovered, 1);
    assert_eq!(summary.imported, 1);
    assert_eq!(all_tracks(&storage).len(), 1);
}

#[test]
fn changed_files_are_updated_in_place() {
    let directory = TempDir::new("update");
    let music = TempDir::new("update-music");
    let file = tagged_wav(&music, "track.wav");

    let storage = storage_with_artwork(&directory);
    import(&storage, std::slice::from_ref(&music.path));

    // Rewrite the file so its size and modification time differ.
    write_wav(&file, 2).expect("rewrite wav");
    let mut tagged = lofty::read_from_path(&file).expect("read rewav");
    let mut tag = Tag::new(TagType::Id3v2);
    tag.set_title("Midnight Drive (Extended)".to_owned());
    tag.set_track(4);
    tagged.insert_tag(tag);
    tagged
        .save_to_path(&file, WriteOptions::default())
        .expect("write tag");

    let (summary, _) = import(&storage, std::slice::from_ref(&music.path));
    assert_eq!(summary.updated, 1);
    assert_eq!(summary.imported, 0);
    let tracks = all_tracks(&storage);
    assert_eq!(tracks.len(), 1);
    assert_eq!(tracks[0].title, "Midnight Drive (Extended)");
    assert_eq!(tracks[0].track_number, Some(4));
}

#[test]
fn a_broken_file_does_not_stop_the_rest_of_the_import() {
    let directory = TempDir::new("partial");
    let music = TempDir::new("partial-music");
    tagged_wav(&music, "good.wav");
    std::fs::write(music.join("broken.mp3"), b"garbage").expect("write broken file");

    let storage = storage_with_artwork(&directory);
    let (summary, _) = import(&storage, std::slice::from_ref(&music.path));

    assert_eq!(summary.discovered, 2);
    assert_eq!(summary.imported, 1);
    assert_eq!(summary.failed, 1);
    assert_eq!(summary.failures.len(), 1);
    assert!(summary.failures[0].path.ends_with("broken.mp3"));
    assert!(
        summary.failures[0].reason.contains("metadata"),
        "reason explains the failure: {}",
        summary.failures[0].reason
    );
    assert_eq!(all_tracks(&storage).len(), 1);
}

#[test]
fn explicitly_selected_unsupported_files_are_reported() {
    let directory = TempDir::new("unsupported-selection");
    let text = directory.join("notes.txt");
    std::fs::write(&text, b"not audio").expect("write text file");

    let storage = storage_with_artwork(&directory);
    let (summary, _) = import(&storage, &[text]);

    assert_eq!(summary.failed, 1);
    assert_eq!(summary.failures[0].reason, "Unsupported audio format");
    assert!(all_tracks(&storage).is_empty());
}

#[test]
fn missing_files_are_marked_but_never_deleted() {
    let directory = TempDir::new("missing");
    let music = TempDir::new("missing-music");
    let file = tagged_wav(&music, "track.wav");

    let storage = storage_with_artwork(&directory);
    import(&storage, std::slice::from_ref(&music.path));
    assert_eq!(all_tracks(&storage).len(), 1);

    std::fs::remove_file(&file).expect("delete file");
    import(&storage, std::slice::from_ref(&music.path));

    let tracks = all_tracks(&storage);
    assert_eq!(tracks.len(), 1, "the record survives");
    assert!(tracks[0].is_missing, "the track is flagged as missing");
}

#[test]
fn a_returning_file_clears_the_missing_marker() {
    let directory = TempDir::new("returning");
    let music = TempDir::new("returning-music");
    let file = tagged_wav(&music, "track.wav");

    let storage = storage_with_artwork(&directory);
    import(&storage, std::slice::from_ref(&music.path));

    let content = std::fs::read(&file).expect("read file");
    std::fs::remove_file(&file).expect("delete file");
    import(&storage, std::slice::from_ref(&music.path));
    assert!(all_tracks(&storage)[0].is_missing);

    std::fs::write(&file, content).expect("restore file");
    import(&storage, std::slice::from_ref(&music.path));

    let tracks = all_tracks(&storage);
    assert_eq!(tracks.len(), 1);
    assert!(!tracks[0].is_missing, "the track is present again");
}

#[test]
fn cancelling_stops_before_any_file_is_written() {
    let directory = TempDir::new("cancel");
    let music = TempDir::new("cancel-music");
    tagged_wav(&music, "one.wav");
    tagged_wav(&music, "two.wav");

    let storage = storage_with_artwork(&directory);
    let cancel = AtomicBool::new(true);
    let mut events = Vec::new();
    let summary = import_paths(
        storage.connection(),
        storage.artwork_dir(),
        std::slice::from_ref(&music.path),
        &cancel,
        &mut |progress| events.push(progress),
    )
    .expect("import runs");

    assert!(summary.cancelled);
    assert_eq!(summary.imported, 0);
    assert!(all_tracks(&storage).is_empty());
}

#[test]
fn folders_are_remembered_and_rescanned() {
    let directory = TempDir::new("folders");
    let music = TempDir::new("folders-music");
    tagged_wav(&music, "track.wav");

    let storage = storage_with_artwork(&directory);
    let folder_path = music.path.display().to_string();
    library_repo::upsert_folder(storage.connection(), &folder_path, 10).expect("add folder");

    let folders = library_repo::list_folders(storage.connection()).expect("list folders");
    assert_eq!(folders.len(), 1);
    assert_eq!(folders[0].path, folder_path);
    assert_eq!(folders[0].track_count, 0);

    import(&storage, std::slice::from_ref(&music.path));

    let folders = library_repo::list_folders(storage.connection()).expect("list folders");
    assert_eq!(folders[0].track_count, 1);
    assert!(folders[0].last_scanned_at.is_some());

    assert!(library_repo::remove_folder(storage.connection(), &folder_path).expect("remove"));
    assert!(library_repo::list_folders(storage.connection())
        .expect("list folders")
        .is_empty());
    assert_eq!(
        all_tracks(&storage).len(),
        1,
        "removing a folder keeps the tracks"
    );
}

#[test]
fn an_unreadable_subdirectory_never_marks_its_tracks_missing() {
    let directory = TempDir::new("incomplete-scan");
    let music = TempDir::new("incomplete-music");
    let locked = music.join("locked");
    std::fs::create_dir_all(&locked).expect("create subdirectory");
    tagged_wav_at(&locked.join("nested.wav"));
    tagged_wav(&music, "top.wav");

    let storage = storage_with_artwork(&directory);
    let folder_path = music.path.display().to_string();
    library_repo::upsert_folder(storage.connection(), &folder_path, 10).expect("add folder");

    let (first, _) = import(&storage, std::slice::from_ref(&music.path));
    assert_eq!(first.imported, 2, "both files import on a healthy scan");

    // Give the nested track a real missing marker through a complete scan.
    let nested = locked.join("nested.wav");
    let nested_bytes = std::fs::read(&nested).expect("read nested file");
    std::fs::remove_file(&nested).expect("delete nested file");
    import(&storage, std::slice::from_ref(&music.path));
    assert!(
        all_tracks(&storage)
            .iter()
            .any(|track| track.is_missing && track.file_path.ends_with("nested.wav")),
        "a complete scan flags the deleted file"
    );
    std::fs::write(&nested, &nested_bytes).expect("restore nested file");

    let scanned_at = folder_by_path(&storage, &music.path)
        .last_scanned_at
        .expect("a complete scan records the time");

    // Third scan: the subdirectory cannot be read, so its contents are unseen.
    fail_traversal_under(&locked);
    let (second, _) = import(&storage, std::slice::from_ref(&music.path));
    clear_test_hooks();

    assert_eq!(second.incomplete_scans, 1, "the failed walk is reported");
    assert!(
        second
            .failures
            .iter()
            .any(|failure| failure.path.ends_with("locked")),
        "the unreadable directory is named: {:?}",
        second.failures
    );

    let tracks = all_tracks(&storage);
    assert_eq!(tracks.len(), 2, "no record was removed");
    let top = tracks
        .iter()
        .find(|track| track.file_path.ends_with("top.wav"))
        .expect("record for the readable file");
    assert!(!top.is_missing, "a file the walk did see stays present");
    let nested = tracks
        .iter()
        .find(|track| track.file_path.ends_with("nested.wav"))
        .expect("record inside the unreadable subtree");
    assert!(
        nested.is_missing,
        "an existing missing marker survives an incomplete scan untouched"
    );
    assert_eq!(
        folder_by_path(&storage, &music.path).last_scanned_at,
        Some(scanned_at),
        "an incomplete scan does not claim to have scanned the folder"
    );
}

#[test]
fn complete_folders_still_reconcile_when_another_folder_is_incomplete() {
    let directory = TempDir::new("mixed-scan");
    let healthy = TempDir::new("mixed-healthy");
    let damaged = TempDir::new("mixed-damaged");
    let locked = damaged.join("locked");
    std::fs::create_dir_all(&locked).expect("create subdirectory");

    let deleted = tagged_wav(&healthy, "deleted.wav");
    tagged_wav(&healthy, "kept.wav");
    tagged_wav_at(&locked.join("nested.wav"));

    let storage = storage_with_artwork(&directory);
    for folder in [&healthy.path, &damaged.path] {
        library_repo::upsert_folder(storage.connection(), &folder.display().to_string(), 10)
            .expect("add folder");
    }
    let roots = [healthy.path.clone(), damaged.path.clone()];
    let (first, _) = import(&storage, &roots);
    assert_eq!(first.imported, 3);
    let damaged_scanned_at = folder_by_path(&storage, &damaged.path)
        .last_scanned_at
        .expect("scanned");

    std::fs::remove_file(&deleted).expect("delete a file from the healthy folder");
    fail_traversal_under(&locked);
    let (second, _) = import(&storage, &roots);
    clear_test_hooks();

    assert_eq!(second.incomplete_scans, 1);
    let tracks = all_tracks(&storage);
    assert_eq!(tracks.len(), 3, "every record survives");

    let deleted_track = tracks
        .iter()
        .find(|track| track.file_path.ends_with("deleted.wav"))
        .expect("record for the deleted file");
    assert!(
        deleted_track.is_missing,
        "the fully scanned folder still reconciles"
    );
    let nested_track = tracks
        .iter()
        .find(|track| track.file_path.ends_with("nested.wav"))
        .expect("record inside the unreadable subtree");
    assert!(
        !nested_track.is_missing,
        "the incomplete folder is left alone"
    );
    assert_eq!(
        folder_by_path(&storage, &damaged.path).last_scanned_at,
        Some(damaged_scanned_at)
    );
}

#[test]
fn cancelling_during_discovery_abandons_the_scan_without_reconciling() {
    let directory = TempDir::new("cancel-discovery");
    let music = TempDir::new("cancel-discovery-music");
    let first = tagged_wav(&music, "one.wav");
    tagged_wav(&music, "two.wav");
    tagged_wav(&music, "three.wav");

    let storage = storage_with_artwork(&directory);
    let folder_path = music.path.display().to_string();
    library_repo::upsert_folder(storage.connection(), &folder_path, 10).expect("add folder");
    import(&storage, std::slice::from_ref(&music.path));
    let scanned_at = folder_by_path(&storage, &music.path)
        .last_scanned_at
        .expect("scanned");

    std::fs::remove_file(&first).expect("delete a file that reconciliation would flag");
    cancel_after_discovering(1);
    let (summary, events) = import(&storage, std::slice::from_ref(&music.path));
    clear_test_hooks();

    assert!(summary.cancelled, "the summary says the scan was cancelled");
    assert_eq!(
        summary.discovered, 1,
        "the walk stopped after the first file instead of reading the whole folder"
    );
    assert_eq!(summary.imported, 0, "a cancelled scan writes nothing");
    assert_eq!(summary.incomplete_scans, 0, "nothing was reconciled");
    assert!(
        events.is_empty(),
        "an abandoned discovery emits no progress events"
    );

    let tracks = all_tracks(&storage);
    assert_eq!(tracks.len(), 3, "records are preserved");
    assert!(
        tracks.iter().all(|track| !track.is_missing),
        "a cancelled discovery never marks files missing"
    );
    assert_eq!(
        folder_by_path(&storage, &music.path).last_scanned_at,
        Some(scanned_at),
        "the folder is not marked as rescanned"
    );
}

#[test]
fn cancelling_after_discovery_never_reconciles_missing_files() {
    let directory = TempDir::new("cancel-processing");
    let music = TempDir::new("cancel-processing-music");
    let first = tagged_wav(&music, "one.wav");
    tagged_wav(&music, "two.wav");

    let storage = storage_with_artwork(&directory);
    import(&storage, std::slice::from_ref(&music.path));
    std::fs::remove_file(&first).expect("delete a file");

    let cancel = AtomicBool::new(false);
    let mut events = Vec::new();
    let summary = import_paths(
        storage.connection(),
        storage.artwork_dir(),
        std::slice::from_ref(&music.path),
        &cancel,
        &mut |progress| {
            if progress.phase == ImportPhase::Scanning {
                cancel.store(true, Ordering::SeqCst);
            }
            events.push(progress);
        },
    )
    .expect("import runs");

    assert!(summary.cancelled);
    assert!(
        events
            .iter()
            .any(|event| event.phase == ImportPhase::Scanning),
        "the scan phase was reported before the cancel landed"
    );
    let tracks = all_tracks(&storage);
    assert_eq!(tracks.len(), 2);
    assert!(
        tracks.iter().all(|track| !track.is_missing),
        "an interrupted run leaves markers untouched"
    );
}

#[test]
fn cancelling_between_roots_reports_the_files_already_discovered() {
    let directory = TempDir::new("cancel-between-roots");
    let first = TempDir::new("cancel-between-first");
    let second = TempDir::new("cancel-between-second");
    tagged_wav(&first, "a.wav");
    tagged_wav(&first, "b.wav");
    tagged_wav(&second, "c.wav");
    tagged_wav(&second, "d.wav");
    tagged_wav(&second, "e.wav");

    let storage = storage_with_artwork(&directory);
    for folder in [&first.path, &second.path] {
        library_repo::upsert_folder(storage.connection(), &folder.display().to_string(), 10)
            .expect("add folder");
    }

    // The first root is scanned completely; the cancel lands before the second.
    cancel_at_root(1);
    let (summary, events) = import(&storage, &[first.path.clone(), second.path.clone()]);
    clear_test_hooks();

    assert!(summary.cancelled);
    assert_eq!(
        summary.discovered, 2,
        "the two files from the completed root are reported"
    );
    assert_eq!(summary.imported, 0, "a cancelled run writes nothing");
    assert_eq!(summary.incomplete_scans, 0, "nothing was reconciled");
    assert!(events.is_empty(), "no progress events for an abandoned run");
    assert!(
        all_tracks(&storage).is_empty(),
        "the second root was never read"
    );
    assert_eq!(
        folder_by_path(&storage, &first.path).last_scanned_at,
        None,
        "a cancelled run does not claim to have scanned the folder"
    );
}
