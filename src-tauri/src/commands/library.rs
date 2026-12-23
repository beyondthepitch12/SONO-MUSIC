//! Library commands.
//!
//! Import and rescan run on a blocking worker with their own SQLite connection:
//! the UI keeps reading the library (WAL snapshot) while rows are written, and a
//! long import never holds the primary connection.

use std::path::PathBuf;

use tauri::ipc::Response;
use tauri::{AppHandle, Emitter, State};

use crate::error::CommandError;
use crate::library::artwork;
use crate::library::import;
use crate::library::metadata::SUPPORTED_EXTENSIONS;
use crate::models::{
    Album, Artist, ImportProgress, ImportSummary, LibraryFolder, SearchQuery, TrackPage, TrackQuery,
};
use crate::storage::library_repo;
use crate::AppStateHandle;

/// Event name carrying `ImportProgress` payloads to the UI.
pub const IMPORT_PROGRESS_EVENT: &str = "sono://import-progress";

#[tauri::command]
pub fn library_supported_formats() -> Vec<&'static str> {
    SUPPORTED_EXTENSIONS.to_vec()
}

#[tauri::command]
pub fn library_list_tracks(
    state: State<'_, AppStateHandle>,
    query: Option<TrackQuery>,
) -> Result<TrackPage, CommandError> {
    let query = query.unwrap_or_default();
    state.with_storage(|storage| {
        let (tracks, total) = library_repo::list_tracks(storage.connection(), &query)?;
        Ok(TrackPage { tracks, total })
    })
}

#[tauri::command]
pub fn library_list_albums(
    state: State<'_, AppStateHandle>,
    query: Option<SearchQuery>,
) -> Result<Vec<Album>, CommandError> {
    let query = query.unwrap_or_default();
    state.with_storage(|storage| {
        let albums = library_repo::list_albums(
            storage.connection(),
            query.search.as_deref(),
            query.limit(),
        )?;
        Ok(albums)
    })
}

#[tauri::command]
pub fn library_list_artists(
    state: State<'_, AppStateHandle>,
    query: Option<SearchQuery>,
) -> Result<Vec<Artist>, CommandError> {
    let query = query.unwrap_or_default();
    state.with_storage(|storage| {
        let artists = library_repo::list_artists(
            storage.connection(),
            query.search.as_deref(),
            query.limit(),
        )?;
        Ok(artists)
    })
}

#[tauri::command]
pub fn library_list_folders(
    state: State<'_, AppStateHandle>,
) -> Result<Vec<LibraryFolder>, CommandError> {
    state.with_storage(|storage| {
        library_repo::list_folders(storage.connection()).map_err(Into::into)
    })
}

/// Registers a folder so it can be rescanned later. The folder is not scanned here.
#[tauri::command]
pub fn library_add_folder(
    state: State<'_, AppStateHandle>,
    path: String,
) -> Result<LibraryFolder, CommandError> {
    let folder = canonical_folder(&path)?;
    state.with_storage(|storage| {
        library_repo::upsert_folder(storage.connection(), &folder, import::now_ms())
            .map_err(Into::into)
    })
}

/// Removes a folder from the watch list. Tracks stay in the library: SONO never
/// deletes user data as a side effect of a configuration change.
#[tauri::command]
pub fn library_remove_folder(
    state: State<'_, AppStateHandle>,
    path: String,
) -> Result<bool, CommandError> {
    state.with_storage(|storage| {
        library_repo::remove_folder(storage.connection(), &path).map_err(Into::into)
    })
}

/// Imports specific files or folders chosen by the user.
#[tauri::command]
pub async fn library_import_paths(
    app: AppHandle,
    state: State<'_, AppStateHandle>,
    paths: Vec<String>,
) -> Result<ImportSummary, CommandError> {
    let roots: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
    if roots.is_empty() {
        return Err(CommandError::invalid_input(
            "No files or folders were selected",
        ));
    }
    run_import(app, state.inner().clone(), roots).await
}

#[tauri::command]
pub async fn library_rescan_folder(
    app: AppHandle,
    state: State<'_, AppStateHandle>,
    path: String,
) -> Result<ImportSummary, CommandError> {
    let root = PathBuf::from(&path);
    run_import(app, state.inner().clone(), vec![root]).await
}

#[tauri::command]
pub async fn library_rescan_all(
    app: AppHandle,
    state: State<'_, AppStateHandle>,
) -> Result<ImportSummary, CommandError> {
    let handle = state.inner().clone();
    let roots = handle.with_storage(|storage| {
        let folders = library_repo::list_folders(storage.connection())?;
        Ok(folders
            .into_iter()
            .map(|folder| PathBuf::from(folder.path))
            .collect::<Vec<_>>())
    })?;

    if roots.is_empty() {
        return Err(CommandError::invalid_input(
            "Add a music folder before rescanning",
        ));
    }

    run_import(app, handle, roots).await
}

#[tauri::command]
pub fn library_cancel_import(state: State<'_, AppStateHandle>) -> bool {
    state.cancel_import()
}

#[tauri::command]
pub fn library_import_status(state: State<'_, AppStateHandle>) -> bool {
    state.is_importing()
}

/// Returns the raw artwork bytes for one track, or an error when it has none.
#[tauri::command]
pub fn library_read_artwork(
    state: State<'_, AppStateHandle>,
    track_id: String,
) -> Result<Response, CommandError> {
    state.with_storage(|storage| {
        let Some(file_name) =
            library_repo::artwork_path_for_track(storage.connection(), &track_id)?
        else {
            return Err(CommandError::new(
                "artwork-not-found",
                "This track has no embedded artwork",
            ));
        };

        let path = artwork::resolve(storage.artwork_dir(), &file_name).ok_or_else(|| {
            CommandError::new("artwork-not-found", "The artwork reference is invalid")
        })?;

        let bytes = std::fs::read(&path).map_err(|error| {
            CommandError::new(
                "artwork-not-found",
                format!("The artwork file is unavailable: {error}"),
            )
        })?;

        Ok(Response::new(bytes))
    })
}

fn canonical_folder(path: &str) -> Result<String, CommandError> {
    let path = PathBuf::from(path);
    if !path.is_dir() {
        return Err(CommandError::invalid_input(
            "Choose an existing folder to add to the library",
        ));
    }

    let canonical = std::fs::canonicalize(&path)
        .map_err(|error| CommandError::invalid_input(format!("Folder is not readable: {error}")))?;

    Ok(canonical.display().to_string())
}

async fn run_import(
    app: AppHandle,
    handle: AppStateHandle,
    roots: Vec<PathBuf>,
) -> Result<ImportSummary, CommandError> {
    let guard = handle.try_start_import()?;

    tauri::async_runtime::spawn_blocking(move || {
        let result = (|| {
            let (connection, artwork_dir) = handle.worker_connection()?;
            let cancel = handle.cancel_flag();

            let mut report = |progress: ImportProgress| {
                if let Err(error) = app.emit(IMPORT_PROGRESS_EVENT, progress) {
                    eprintln!("[sono] could not emit import progress: {error}");
                }
            };

            import::import_paths(&connection, &artwork_dir, &roots, cancel, &mut report)
                .map_err(CommandError::from)
        })();

        drop(guard);
        result
    })
    .await
    .map_err(|error| CommandError::storage(format!("The import worker stopped: {error}")))?
}
