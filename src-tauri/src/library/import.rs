//! Import pipeline: folder scanning, metadata extraction, and database writes.
//!
//! The pipeline is synchronous and owns no threads; the command layer runs it on
//! a blocking worker so the webview stays responsive, and hands in a cancellation
//! flag plus a progress callback. Every file is processed independently: one
//! unreadable track never aborts the rest of the import.

#[cfg(test)]
use std::cell::Cell;
use std::cell::RefCell;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::Connection;
use walkdir::WalkDir;

use super::artwork;
use super::metadata::{self, MetadataError};
use crate::models::{ImportFailure, ImportPhase, ImportProgress, ImportSummary};
use crate::storage::library_repo::{self, TrackInput, UpsertOutcome};
use crate::storage::StorageError;

/// Failures are listed individually up to this many entries; the counters keep going.
pub const MAX_REPORTED_FAILURES: usize = 50;

/// Files between progress events. Small enough to feel live, large enough that a
/// thousand-file import does not flood the IPC channel.
const PROGRESS_INTERVAL: u32 = 15;

const MAX_REASON_LENGTH: usize = 300;

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

fn truncate_reason(reason: impl AsRef<str>) -> String {
    let reason = reason.as_ref().trim();
    match reason.char_indices().nth(MAX_REASON_LENGTH) {
        Some((index, _)) => format!("{}…", &reason[..index]),
        None => reason.to_owned(),
    }
}

/// Longest accepted text of an explicit selection failure path.
fn describe(path: &Path) -> String {
    path.display().to_string()
}

struct ImportCounters {
    discovered: u32,
    imported: u32,
    updated: u32,
    skipped: u32,
    failed: u32,
    ignored: u32,
    cancelled: bool,
    incomplete_scans: u32,
    failures: Vec<ImportFailure>,
}

impl ImportCounters {
    fn new() -> Self {
        Self {
            discovered: 0,
            imported: 0,
            updated: 0,
            skipped: 0,
            failed: 0,
            ignored: 0,
            cancelled: false,
            incomplete_scans: 0,
            failures: Vec::new(),
        }
    }

    fn fail(&mut self, path: &Path, reason: impl AsRef<str>) {
        self.failed += 1;
        if self.failures.len() < MAX_REPORTED_FAILURES {
            self.failures.push(ImportFailure {
                path: describe(path),
                reason: truncate_reason(reason),
            });
        }
    }

    fn progress(&self, phase: ImportPhase, processed: u32, current: &Path) -> ImportProgress {
        ImportProgress {
            phase,
            processed,
            total: self.discovered,
            imported: self.imported,
            updated: self.updated,
            skipped: self.skipped,
            failed: self.failed,
            current_file: Some(current.display().to_string()),
        }
    }

    fn into_summary(self) -> ImportSummary {
        ImportSummary {
            discovered: self.discovered,
            imported: self.imported,
            updated: self.updated,
            skipped: self.skipped,
            failed: self.failed,
            ignored: self.ignored,
            cancelled: self.cancelled,
            incomplete_scans: self.incomplete_scans,
            failures: self.failures,
        }
    }
}

fn count_unique(files: &[PathBuf]) -> u32 {
    let unique: HashSet<&PathBuf> = files.iter().collect();
    u32::try_from(unique.len()).unwrap_or(u32::MAX)
}

/// Summary for a cancelled run: nothing was processed, so only the files found
/// before the stop are reported. A cancel between roots keeps the files collected
/// from the roots that were scanned completely.
fn cancelled_summary(mut counters: ImportCounters, files: &[PathBuf]) -> ImportSummary {
    counters.cancelled = true;
    counters.discovered = count_unique(files);
    counters.into_summary()
}

/// Outcome of walking one root folder.
///
/// `complete` is the precondition for reconciling missing files: an interrupted or
/// partially unreadable walk cannot tell "file deleted" apart from "file unseen".
struct FolderScan {
    root: PathBuf,
    complete: bool,
}

enum FileOutcome {
    Imported,
    Updated,
    Unchanged,
}

/// Runs an import over the supplied roots (folders or files) and returns a summary.
///
/// `report` is called during discovery and while processing, never after the
/// function returns. Callers that run this on a worker thread forward the events
/// to the UI.
pub fn import_paths(
    conn: &Connection,
    artwork_dir: &Path,
    roots: &[PathBuf],
    cancel: &AtomicBool,
    report: &mut dyn FnMut(ImportProgress),
) -> Result<ImportSummary, StorageError> {
    let mut counters = ImportCounters::new();
    let mut files: Vec<PathBuf> = Vec::new();
    let mut folder_scans: Vec<FolderScan> = Vec::new();

    for (index, root) in roots.iter().enumerate() {
        note_root_start(index, cancel);

        if cancel.load(Ordering::SeqCst) {
            return Ok(cancelled_summary(counters, &files));
        }

        if root.is_dir() {
            let complete = collect_folder(root, cancel, &mut files, &mut counters);

            // A cancelled discovery has no trustworthy file list, so nothing is
            // written and no folder is reconciled.
            if cancel.load(Ordering::SeqCst) {
                return Ok(cancelled_summary(counters, &files));
            }

            folder_scans.push(FolderScan {
                root: root.clone(),
                complete,
            });
        } else if root.is_file() {
            if metadata::is_supported_path(root) {
                files.push(root.clone());
            } else {
                counters.fail(root, "Unsupported audio format");
            }
        } else {
            counters.fail(root, "Path does not exist or is not readable");
        }
    }

    // A file selected twice, or present in two overlapping folders, is processed once.
    let mut unique: Vec<PathBuf> = Vec::new();
    let mut claimed: HashSet<PathBuf> = HashSet::new();
    for file in files {
        if claimed.insert(file.clone()) {
            unique.push(file);
        }
    }

    counters.discovered = u32::try_from(unique.len()).unwrap_or(u32::MAX);
    report(ImportProgress {
        phase: ImportPhase::Scanning,
        processed: 0,
        total: counters.discovered,
        imported: 0,
        updated: 0,
        skipped: 0,
        failed: 0,
        current_file: None,
    });

    let mut seen: HashSet<String> = HashSet::new();
    let now = now_ms();

    for (index, file) in unique.iter().enumerate() {
        if cancel.load(Ordering::SeqCst) {
            counters.cancelled = true;
            break;
        }

        let processed = u32::try_from(index + 1).unwrap_or(u32::MAX);

        match process_file(conn, artwork_dir, file, now, &mut seen) {
            Ok(FileOutcome::Imported) => counters.imported += 1,
            Ok(FileOutcome::Updated) => counters.updated += 1,
            Ok(FileOutcome::Unchanged) => counters.skipped += 1,
            Err(reason) => counters.fail(file, reason),
        }

        if processed % PROGRESS_INTERVAL == 0 || processed == counters.discovered {
            report(counters.progress(ImportPhase::Importing, processed, file));
        }
    }

    if !counters.cancelled {
        report(ImportProgress {
            phase: ImportPhase::Finishing,
            processed: counters.discovered,
            total: counters.discovered,
            imported: counters.imported,
            updated: counters.updated,
            skipped: counters.skipped,
            failed: counters.failed,
            current_file: None,
        });

        for scan in &folder_scans {
            // An incomplete walk cannot distinguish a deleted file from one that
            // was never visited, so its rows and markers stay exactly as they are.
            if !scan.complete {
                counters.incomplete_scans += 1;
                continue;
            }

            let folder = describe(&scan.root);
            let exists = scan.root.exists();
            if exists {
                library_repo::mark_missing_in_folder(conn, &folder, &seen, now)?;
            }
            library_repo::mark_folder_scanned(conn, &folder, now, !exists)?;
        }
    }

    Ok(counters.into_summary())
}

/// Walks one root folder and reports whether the walk visited everything readable.
///
/// Returns `false` when traversal reported an error or the caller cancelled, which
/// is the signal `import_paths` uses to skip missing-file reconciliation.
/// Cancellation is checked per entry and never emits progress, so a cancel request
/// stops the walk promptly without flooding the IPC channel.
fn collect_folder(
    root: &Path,
    cancel: &AtomicBool,
    files: &mut Vec<PathBuf>,
    counters: &mut ImportCounters,
) -> bool {
    // `filter_entry` cannot borrow `counters`, so deliberate traversal failures are
    // collected here and folded into the counters after the walk.
    let pruned: RefCell<Vec<(PathBuf, String)>> = RefCell::new(Vec::new());

    let walker = WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .filter_entry(|entry| {
            if is_hidden(entry.path()) {
                return false;
            }
            if let Some(reason) = forced_traversal_failure(entry.path()) {
                pruned
                    .borrow_mut()
                    .push((entry.path().to_path_buf(), reason));
                return false;
            }
            true
        });

    let mut complete = true;

    for entry in walker {
        if cancel.load(Ordering::SeqCst) {
            complete = false;
            break;
        }

        match entry {
            Ok(entry) => {
                if !entry.file_type().is_file() {
                    continue;
                }
                if metadata::is_supported_path(entry.path()) {
                    files.push(entry.into_path());
                    note_discovered_file(cancel, files.len());
                } else {
                    counters.ignored += 1;
                }
            }
            Err(error) => {
                // Unreadable subdirectories are reported, not fatal — but they make
                // this scan incomplete, because their contents were never seen.
                complete = false;
                let path = error
                    .path()
                    .map(Path::to_path_buf)
                    .unwrap_or_else(|| root.to_path_buf());
                counters.fail(&path, format!("Could not read folder entry: {error}"));
            }
        }
    }

    let pruned = pruned.into_inner();
    if !pruned.is_empty() {
        complete = false;
        for (path, reason) in pruned {
            counters.fail(&path, reason);
        }
    }

    complete
}

#[cfg(test)]
thread_local! {
    /// Subtree a test wants traversal of to fail.
    ///
    /// A real unreadable directory cannot be produced portably: CI and containers
    /// run tests as root, where mode bits do not deny access.
    static FAILED_TRAVERSAL_ROOT: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
    /// Number of discovered files after which a test asks for cancellation.
    static CANCEL_AFTER_FILE: Cell<Option<u32>> = const { Cell::new(None) };
    /// Root index at which a test asks for cancellation, before it is scanned.
    static CANCEL_AT_ROOT: Cell<Option<usize>> = const { Cell::new(None) };
}

#[cfg(test)]
pub(crate) fn fail_traversal_under(path: &Path) {
    FAILED_TRAVERSAL_ROOT.with(|slot| *slot.borrow_mut() = Some(path.to_path_buf()));
}

#[cfg(test)]
pub(crate) fn cancel_after_discovering(files: u32) {
    CANCEL_AFTER_FILE.with(|slot| slot.set(Some(files)));
}

#[cfg(test)]
pub(crate) fn cancel_at_root(index: usize) {
    CANCEL_AT_ROOT.with(|slot| slot.set(Some(index)));
}

/// Resets every hook so a test cannot inherit another test's fault injection.
#[cfg(test)]
pub(crate) fn clear_test_hooks() {
    FAILED_TRAVERSAL_ROOT.with(|slot| *slot.borrow_mut() = None);
    CANCEL_AFTER_FILE.with(|slot| slot.set(None));
    CANCEL_AT_ROOT.with(|slot| slot.set(None));
}

#[cfg(test)]
fn forced_traversal_failure(path: &Path) -> Option<String> {
    FAILED_TRAVERSAL_ROOT.with(|slot| {
        slot.borrow()
            .as_ref()
            .filter(|blocked| path.starts_with(blocked))
            .map(|_| "Simulated unreadable directory".to_owned())
    })
}

#[cfg(not(test))]
fn forced_traversal_failure(_path: &Path) -> Option<String> {
    None
}

#[cfg(test)]
fn note_discovered_file(cancel: &AtomicBool, discovered: usize) {
    CANCEL_AFTER_FILE.with(|slot| {
        let reached = slot
            .get()
            .and_then(|limit| usize::try_from(limit).ok())
            .is_some_and(|limit| discovered >= limit);
        if reached {
            slot.set(None);
            cancel.store(true, Ordering::SeqCst);
        }
    });
}

#[cfg(not(test))]
fn note_discovered_file(_cancel: &AtomicBool, _discovered: usize) {}

#[cfg(test)]
fn note_root_start(index: usize, cancel: &AtomicBool) {
    CANCEL_AT_ROOT.with(|slot| {
        if slot.get() == Some(index) {
            slot.set(None);
            cancel.store(true, Ordering::SeqCst);
        }
    });
}

#[cfg(not(test))]
fn note_root_start(_index: usize, _cancel: &AtomicBool) {}

/// Skips dot-directories such as `.git` and OS metadata folders.
fn is_hidden(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with('.') || name == "System Volume Information")
}

fn process_file(
    conn: &Connection,
    artwork_dir: &Path,
    path: &Path,
    now: i64,
    seen: &mut HashSet<String>,
) -> Result<FileOutcome, String> {
    let canonical = std::fs::canonicalize(path)
        .map_err(|error| format!("Cannot access file: {}", truncate_reason(error.to_string())))?;
    let file_path = canonical.display().to_string();
    seen.insert(file_path.clone());

    let stats = std::fs::metadata(&canonical).map_err(|error| {
        format!(
            "Cannot read file information: {}",
            truncate_reason(error.to_string())
        )
    })?;
    let size = i64::try_from(stats.len()).unwrap_or(i64::MAX);
    let modified_ms = stats
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|elapsed| i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or(0);

    let existing = library_repo::find_track_state(conn, &file_path)
        .map_err(|error| format!("Could not read the library: {error}"))?;

    if let Some(state) = &existing {
        let unchanged = state.file_size_bytes == Some(size)
            && state.file_modified_ms == Some(modified_ms)
            && state.missing_since.is_none();
        if unchanged {
            return Ok(FileOutcome::Unchanged);
        }
        if state.file_size_bytes == Some(size) && state.file_modified_ms == Some(modified_ms) {
            // Same file that was missing at the last scan: mark it present again.
            library_repo::mark_track_present(conn, &state.id, now)
                .map_err(|error| format!("Could not update the library: {error}"))?;
            return Ok(FileOutcome::Unchanged);
        }
    }

    let raw = match metadata::read_metadata(&canonical) {
        Ok(raw) => raw,
        Err(MetadataError::UnsupportedFormat) => return Err("Unsupported audio format".to_owned()),
        Err(MetadataError::Unreadable(message)) => {
            return Err(format!(
                "Could not read audio metadata: {}",
                truncate_reason(message)
            ))
        }
    };

    let (artwork_path, artwork_mime) = match &raw.artwork {
        Some(picture) => match artwork::store(artwork_dir, picture) {
            Ok(name) => (Some(name), Some(picture.mime.to_owned())),
            Err(error) => {
                // The track still imports; only its cover is missing.
                eprintln!(
                    "[sono] artwork not stored for {}: {error}",
                    canonical.display()
                );
                (None, None)
            }
        },
        None => (None, None),
    };

    let input = TrackInput {
        title: raw
            .title
            .unwrap_or_else(|| metadata::fallback_title(&canonical)),
        artist_name: raw.artist,
        album_title: raw.album,
        album_artist: raw.album_artist,
        duration_ms: raw.duration_ms,
        track_number: raw.track_number,
        disc_number: raw.disc_number,
        genre: raw.genre,
        release_year: raw.release_year,
        format: raw.format,
        bitrate_kbps: raw.bitrate_kbps,
        sample_rate_hz: raw.sample_rate_hz,
        file_path: file_path.clone(),
        file_size_bytes: size,
        file_modified_ms: modified_ms,
        artwork_path: artwork_path.clone(),
        artwork_mime,
    };

    let outcome = library_repo::upsert_track(conn, existing.as_ref(), &input, now)
        .map_err(|error| format!("Could not save the track: {error}"))?;

    if let Some(previous) = existing.and_then(|state| state.artwork_path) {
        if Some(previous.as_str()) != artwork_path.as_deref() {
            release_artwork(conn, artwork_dir, &previous);
        }
    }

    Ok(match outcome {
        UpsertOutcome::Inserted => FileOutcome::Imported,
        UpsertOutcome::Updated => FileOutcome::Updated,
    })
}

/// Removes an artwork file once no track points at it.
fn release_artwork(conn: &Connection, artwork_dir: &Path, file_name: &str) {
    match library_repo::artwork_reference_count(conn, file_name) {
        Ok(0) => {
            if let Err(error) = artwork::remove(artwork_dir, file_name) {
                eprintln!("[sono] artwork not removed ({file_name}): {error}");
            }
        }
        Ok(_) => {}
        Err(error) => eprintln!("[sono] could not check artwork references: {error}"),
    }
}
