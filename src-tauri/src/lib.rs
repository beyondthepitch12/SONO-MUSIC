//! SONO desktop core.
//!
//! Responsibilities kept here on purpose: owning the SQLite file, running
//! migrations, and exposing a small, typed command surface to the UI. Feature
//! logic for playback and providers stays in the frontend modules until a
//! platform-specific reason appears to move it down.

mod commands;
mod error;
mod library;
mod models;
mod playback;
mod storage;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use rusqlite::Connection;
use serde::Serialize;
use tauri::Manager;

use crate::error::CommandError;
use crate::playback::engine::{PlaybackEngine, PlaybackHandle};
use crate::storage::Storage;

/// Storage is opened once at startup. A failure is reported to the UI rather than
/// crashing the app, so diagnostics stay readable and the user sees the truth.
enum StorageState {
    Ready(Storage),
    Failed { path: PathBuf, message: String },
}

/// Shared application state, managed by Tauri and cloned into commands.
pub struct AppState {
    storage: Mutex<StorageState>,
    import_running: AtomicBool,
    import_cancel: AtomicBool,
    playback: PlaybackEngine,
}

#[derive(Clone)]
pub struct AppStateHandle(Arc<AppState>);

/// Keeps the "one import at a time" flag honest even if the worker panics.
pub struct ImportGuard {
    state: AppStateHandle,
}

impl Drop for ImportGuard {
    fn drop(&mut self) {
        self.state.0.import_cancel.store(false, Ordering::SeqCst);
        self.state.0.import_running.store(false, Ordering::SeqCst);
    }
}

impl AppStateHandle {
    fn new(state: AppState) -> Self {
        Self(Arc::new(state))
    }

    /// Runs `operation` with the primary connection held for the duration.
    pub fn with_storage<T>(
        &self,
        operation: impl FnOnce(&Storage) -> Result<T, CommandError>,
    ) -> Result<T, CommandError> {
        let guard = self
            .0
            .storage
            .lock()
            .map_err(|_| CommandError::storage("storage state is unavailable"))?;

        match &*guard {
            StorageState::Ready(storage) => operation(storage),
            StorageState::Failed { message, .. } => Err(CommandError::storage(message.clone())),
        }
    }

    /// A short-lived connection for the import worker, plus the artwork directory.
    ///
    /// The import runs outside the primary connection so the UI keeps reading the
    /// library (WAL gives readers a consistent snapshot) while rows are written.
    pub fn worker_connection(&self) -> Result<(Connection, PathBuf), CommandError> {
        let (path, artwork_dir) = self.with_storage(|storage| {
            Ok((
                storage.path().to_path_buf(),
                storage.artwork_dir().to_path_buf(),
            ))
        })?;

        let connection = Connection::open(&path)?;
        connection.execute_batch(
            "PRAGMA foreign_keys = ON;
             PRAGMA busy_timeout = 5000;",
        )?;

        Ok((connection, artwork_dir))
    }

    pub fn try_start_import(&self) -> Result<ImportGuard, CommandError> {
        if self
            .0
            .import_running
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return Err(CommandError::new(
                "import-in-progress",
                "An import is already running",
            ));
        }

        self.0.import_cancel.store(false, Ordering::SeqCst);
        Ok(ImportGuard {
            state: self.clone(),
        })
    }

    pub fn playback(&self) -> &PlaybackHandle {
        self.0.playback.handle()
    }

    pub fn cancel_flag(&self) -> &AtomicBool {
        &self.0.import_cancel
    }

    pub fn cancel_import(&self) -> bool {
        let running = self.0.import_running.load(Ordering::SeqCst);
        if running {
            self.0.import_cancel.store(true, Ordering::SeqCst);
        }
        running
    }

    pub fn is_importing(&self) -> bool {
        self.0.import_running.load(Ordering::SeqCst)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RuntimeInfo {
    app_version: String,
    tauri_version: String,
    platform: String,
    database_path: String,
    database_ready: bool,
    schema_version: i64,
    database_error: Option<String>,
    supported_formats: Vec<&'static str>,
}

#[tauri::command]
fn runtime_info(state: tauri::State<'_, AppStateHandle>) -> RuntimeInfo {
    let base = RuntimeInfo {
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        tauri_version: tauri::VERSION.to_string(),
        platform: std::env::consts::OS.to_string(),
        database_path: String::new(),
        database_ready: false,
        schema_version: 0,
        database_error: Some("storage state is unavailable".to_string()),
        supported_formats: library::metadata::SUPPORTED_EXTENSIONS.to_vec(),
    };

    let Ok(guard) = state.0.storage.lock() else {
        return base;
    };

    match &*guard {
        StorageState::Ready(storage) => RuntimeInfo {
            app_version: base.app_version,
            tauri_version: base.tauri_version,
            platform: base.platform,
            database_path: database_path_display(storage.path()),
            database_ready: true,
            schema_version: storage.schema_version(),
            database_error: None,
            supported_formats: base.supported_formats,
        },
        StorageState::Failed { path, message } => RuntimeInfo {
            app_version: base.app_version,
            tauri_version: base.tauri_version,
            platform: base.platform,
            database_path: database_path_display(path),
            database_ready: false,
            schema_version: 0,
            database_error: Some(message.clone()),
            supported_formats: base.supported_formats,
        },
    }
}

fn database_path_display(path: &Path) -> String {
    path.display().to_string()
}

fn database_path(app: &tauri::AppHandle) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let directory = app.path().app_data_dir()?;
    Ok(directory.join("sono.sqlite3"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let path = database_path(app.handle())?;

            let state = match Storage::open(&path) {
                Ok(storage) => StorageState::Ready(storage),
                Err(error) => {
                    eprintln!("[sono] storage unavailable at {}: {error}", path.display());
                    StorageState::Failed {
                        path,
                        message: error.to_string(),
                    }
                }
            };

            let handle = AppStateHandle::new(AppState {
                storage: Mutex::new(state),
                import_running: AtomicBool::new(false),
                import_cancel: AtomicBool::new(false),
                playback: PlaybackEngine::start(app.handle().clone()),
            });

            app.manage(handle);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            runtime_info,
            commands::library::library_add_folder,
            commands::library::library_cancel_import,
            commands::library::library_import_paths,
            commands::library::library_import_status,
            commands::library::library_list_albums,
            commands::library::library_list_artists,
            commands::library::library_list_folders,
            commands::library::library_list_tracks,
            commands::library::library_read_artwork,
            commands::library::library_remove_folder,
            commands::library::library_rescan_all,
            commands::library::library_rescan_folder,
            commands::library::library_supported_formats,
            commands::playback::playback_clear_queue,
            commands::playback::playback_enqueue,
            commands::playback::playback_next,
            commands::playback::playback_pause,
            commands::playback::playback_play_queue_index,
            commands::playback::playback_play_track,
            commands::playback::playback_play_tracks,
            commands::playback::playback_previous,
            commands::playback::playback_remove_from_queue,
            commands::playback::playback_resume,
            commands::playback::playback_seek,
            commands::playback::playback_set_muted,
            commands::playback::playback_set_volume,
            commands::playback::playback_state,
            commands::playback::playback_stop,
            commands::playback::playback_supported_formats,
        ])
        .build(tauri::generate_context!())
        .expect("SONO failed to start")
        .run(|app_handle, event| {
            if let tauri::RunEvent::Exit = event {
                if let Some(state) = app_handle.try_state::<AppStateHandle>() {
                    state.playback().shutdown();
                }
            }
        });
}
