//! SONO desktop core.
//!
//! Responsibilities kept here on purpose: owning the SQLite file, running
//! migrations, and exposing a small, typed command surface to the UI. Feature
//! logic (library, playback, downloads) stays in the frontend modules until a
//! platform-specific reason appears to move it down.

mod storage;

use std::path::PathBuf;
use std::sync::Mutex;

use serde::Serialize;
use tauri::Manager;

use crate::storage::Storage;

/// Storage is opened once at startup. A failure is reported to the UI rather than
/// crashing the app, so diagnostics stay readable and the user sees the truth.
enum StorageState {
    Ready(Storage),
    Failed { path: PathBuf, message: String },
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
}

#[tauri::command]
fn runtime_info(state: tauri::State<'_, Mutex<StorageState>>) -> RuntimeInfo {
    let app_version = env!("CARGO_PKG_VERSION").to_string();
    let tauri_version = tauri::VERSION.to_string();
    let platform = std::env::consts::OS.to_string();

    let Ok(guard) = state.lock() else {
        return RuntimeInfo {
            app_version,
            tauri_version,
            platform,
            database_path: String::new(),
            database_ready: false,
            schema_version: 0,
            database_error: Some("storage state is unavailable".to_string()),
        };
    };

    match &*guard {
        StorageState::Ready(storage) => RuntimeInfo {
            app_version,
            tauri_version,
            platform,
            database_path: storage.path().display().to_string(),
            database_ready: true,
            schema_version: storage.schema_version(),
            database_error: None,
        },
        StorageState::Failed { path, message } => RuntimeInfo {
            app_version,
            tauri_version,
            platform,
            database_path: path.display().to_string(),
            database_ready: false,
            schema_version: 0,
            database_error: Some(message.clone()),
        },
    }
}

fn database_path(app: &tauri::AppHandle) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let directory = app.path().app_data_dir()?;
    Ok(directory.join("sono.sqlite3"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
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

            app.manage(Mutex::new(state));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![runtime_info])
        .run(tauri::generate_context!())
        .expect("SONO failed to start");
}
