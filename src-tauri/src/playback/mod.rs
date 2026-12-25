//! Local playback engine.
//!
//! Everything that touches the audio device lives on one dedicated worker thread
//! (see `engine`). That thread owns the output stream for the whole app lifetime,
//! so no command opens a stream and no command blocks on audio I/O.
//!
//! Layers, from the outside in:
//!
//! - `engine` — the worker thread, the request/reply channel, and the state events.
//! - `session` — the playback state machine. Talks to an `AudioOutput`.
//! - `queue` — ordered track list plus the current index. No audio, no I/O.
//! - `output` — the `AudioOutput` trait and the rodio/CPAL implementation.
//!
//! `session` and `queue` never mention rodio, which is what lets the test suite
//! drive the complete state machine with a fake output on a machine with no
//! sound card. The rodio implementation is the only code that needs a device.

use std::path::PathBuf;
use std::time::Duration;

use serde::{Deserialize, Serialize};

pub mod engine;
pub mod output;
pub mod queue;
pub mod session;
pub mod volume;

#[cfg(test)]
mod tests;

/// Stable error codes. They cross the IPC boundary unchanged and the frontend
/// maps each one onto a `SonoErrorCode`, so the UI can react without parsing text.
pub mod codes {
    pub const TRACK_NOT_FOUND: &str = "track-not-found";
    pub const TRACK_MISSING: &str = "track-missing";
    pub const TRACK_UNAVAILABLE: &str = "track-unavailable";
    pub const UNSUPPORTED_FORMAT: &str = "unsupported-format";
    pub const AUDIO_DEVICE_UNAVAILABLE: &str = "audio-device-unavailable";
    pub const PLAYBACK_FAILED: &str = "playback-failed";
    pub const SEEK_FAILED: &str = "seek-failed";
    pub const NOTHING_PLAYING: &str = "nothing-playing";
    pub const INVALID_QUEUE_INDEX: &str = "invalid-queue-index";
    pub const ENGINE_UNAVAILABLE: &str = "engine-unavailable";
    pub const INVALID_INPUT: &str = "invalid-input";
}

/// A playback failure with a stable code and a message written for humans.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaybackError {
    pub code: &'static str,
    pub message: String,
}

impl PlaybackError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    pub fn track_not_found() -> Self {
        Self::new(
            codes::TRACK_NOT_FOUND,
            "That track is no longer in the library.",
        )
    }

    pub fn track_missing(title: &str) -> Self {
        Self::new(
            codes::TRACK_MISSING,
            format!(
                "The file for \"{title}\" is missing. Rescan the folder to update the library."
            ),
        )
    }

    pub fn track_unavailable(title: &str, reason: impl std::fmt::Display) -> Self {
        Self::new(
            codes::TRACK_UNAVAILABLE,
            format!("The file for \"{title}\" could not be read: {reason}"),
        )
    }

    pub fn unsupported_format(title: &str, format: &str) -> Self {
        Self::new(
            codes::UNSUPPORTED_FORMAT,
            format!("SONO cannot decode {format} files yet, so \"{title}\" cannot play."),
        )
    }

    pub fn device_unavailable(reason: impl std::fmt::Display) -> Self {
        Self::new(
            codes::AUDIO_DEVICE_UNAVAILABLE,
            format!("No audio output device is available: {reason}"),
        )
    }

    pub fn playback_failed(reason: impl std::fmt::Display) -> Self {
        Self::new(codes::PLAYBACK_FAILED, reason.to_string())
    }

    pub fn seek_failed(reason: impl std::fmt::Display) -> Self {
        Self::new(
            codes::SEEK_FAILED,
            format!("This track could not seek: {reason}"),
        )
    }

    pub fn nothing_playing() -> Self {
        Self::new(codes::NOTHING_PLAYING, "Nothing is loaded to control.")
    }

    pub fn invalid_queue_index() -> Self {
        Self::new(
            codes::INVALID_QUEUE_INDEX,
            "That queue position does not exist.",
        )
    }
}

impl std::fmt::Display for PlaybackError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for PlaybackError {}

/// A track resolved from the library. The engine only ever receives this, so it
/// never needs a database connection while audio is playing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayableTrack {
    pub id: String,
    pub path: PathBuf,
    pub title: String,
    pub artist_name: Option<String>,
    pub album_title: Option<String>,
    /// Duration recorded by the importer. The decoder's own duration wins when
    /// it reports one, because the tag can be wrong.
    pub duration_hint: Option<Duration>,
    /// Whether the library has embedded artwork for this track. The UI reads this
    /// to choose between a cover and the neutral placeholder, so it must survive
    /// the trip through the queue.
    pub has_artwork: bool,
    pub artwork_mime: Option<String>,
}

impl PlayableTrack {
    pub fn entry(&self, duration: Option<Duration>) -> QueueEntry {
        QueueEntry {
            track_id: self.id.clone(),
            title: self.title.clone(),
            artist_name: self.artist_name.clone(),
            album_title: self.album_title.clone(),
            duration_ms: duration
                .or(self.duration_hint)
                .map(|value| value.as_millis() as i64),
            has_artwork: self.has_artwork,
            artwork_mime: self.artwork_mime.clone(),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PlaybackStatus {
    Idle,
    Loading,
    Playing,
    Paused,
    Ended,
    Error,
}

/// One row of the queue as the UI sees it.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct QueueEntry {
    pub track_id: String,
    pub title: String,
    pub artist_name: Option<String>,
    pub album_title: Option<String>,
    pub duration_ms: Option<i64>,
    pub has_artwork: bool,
    pub artwork_mime: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackFailure {
    pub code: String,
    pub message: String,
}

impl From<&PlaybackError> for PlaybackFailure {
    fn from(error: &PlaybackError) -> Self {
        Self {
            code: error.code.to_string(),
            message: error.message.clone(),
        }
    }
}

/// Where the volume the UI shows comes from.
///
/// `System` means SONO drives the Windows master volume and mute, so the controls
/// affect every application on the machine. `Internal` is the fallback: SONO
/// applies its own gain because the platform offered no system control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VolumeSource {
    System,
    Internal,
}

/// The complete playback state. Every event and every command reply carries one
/// of these with a strictly increasing `revision`, so the UI can drop anything
/// that arrives late instead of letting it overwrite a newer track.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackSnapshot {
    pub revision: u64,
    pub status: PlaybackStatus,
    pub track: Option<QueueEntry>,
    pub position_ms: i64,
    pub duration_ms: Option<i64>,
    pub volume: f32,
    pub muted: bool,
    pub volume_source: VolumeSource,
    pub queue: Vec<QueueEntry>,
    pub queue_index: Option<usize>,
    pub error: Option<PlaybackFailure>,
}

impl PlaybackSnapshot {
    pub fn idle(volume: f32) -> Self {
        Self {
            revision: 0,
            status: PlaybackStatus::Idle,
            track: None,
            position_ms: 0,
            duration_ms: None,
            volume,
            muted: false,
            volume_source: VolumeSource::Internal,
            queue: Vec::new(),
            queue_index: None,
            error: None,
        }
    }
}

/// Requests the UI can make. Every one of them is applied on the audio worker
/// thread, in arrival order, so two rapid commands can never interleave.
#[derive(Debug, Clone)]
pub enum PlaybackRequest {
    PlayQueue {
        tracks: Vec<PlayableTrack>,
        start_index: usize,
    },
    PlayQueueIndex {
        index: usize,
    },
    Enqueue {
        tracks: Vec<PlayableTrack>,
    },
    RemoveFromQueue {
        index: usize,
    },
    ClearQueue,
    Next,
    Previous,
    Pause,
    Resume,
    Stop,
    Seek {
        position: Duration,
    },
    SetVolume {
        volume: f32,
    },
    SetMuted {
        muted: bool,
    },
    Snapshot,
    Shutdown,
}

impl PlaybackRequest {
    pub fn play_track(track: PlayableTrack) -> Self {
        Self::PlayQueue {
            tracks: vec![track],
            start_index: 0,
        }
    }
}
