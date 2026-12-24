//! Errors returned across the IPC boundary.
//!
//! Commands never leak Rust types to the UI: failures are serialised as a
//! `{ code, message }` object that the frontend maps onto `SonoError`. Messages
//! are written for humans and never contain credentials or file contents.

use serde::Serialize;

use crate::playback::PlaybackError;
use crate::storage::StorageError;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandError {
    pub code: &'static str,
    pub message: String,
}

impl CommandError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    pub fn invalid_input(message: impl Into<String>) -> Self {
        Self::new("invalid-input", message)
    }

    pub fn storage(message: impl Into<String>) -> Self {
        Self::new("storage-unavailable", message)
    }
}

impl std::fmt::Display for CommandError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for CommandError {}

impl From<PlaybackError> for CommandError {
    fn from(error: PlaybackError) -> Self {
        Self::new(error.code, error.message)
    }
}

impl From<rusqlite::Error> for CommandError {
    fn from(error: rusqlite::Error) -> Self {
        Self::storage(error.to_string())
    }
}

impl From<StorageError> for CommandError {
    fn from(error: StorageError) -> Self {
        Self::storage(error.to_string())
    }
}

impl From<std::io::Error> for CommandError {
    fn from(error: std::io::Error) -> Self {
        Self::storage(error.to_string())
    }
}

impl From<lofty::error::LoftyError> for CommandError {
    fn from(error: lofty::error::LoftyError) -> Self {
        Self::new("unsupported-file", error.to_string())
    }
}
