//! Playback commands.
//!
//! Every command resolves its track ids against the library first (a short read
//! of the SQLite file), then hands the resolved tracks to the audio worker. The
//! worker never sees a path that did not come from the library, and the UI never
//! gets to name a file directly.

use std::path::PathBuf;
use std::time::Duration;

use tauri::State;

use crate::error::CommandError;
use crate::models::Track;
use crate::playback::output::{is_playable_path, PLAYABLE_EXTENSIONS};
use crate::playback::{codes, PlayableTrack, PlaybackError, PlaybackRequest, PlaybackSnapshot};
use crate::storage::library_repo;
use crate::AppStateHandle;

/// Formats the audio engine can decode, for the Settings screen and diagnostics.
#[tauri::command]
pub fn playback_supported_formats() -> Vec<&'static str> {
    PLAYABLE_EXTENSIONS.to_vec()
}

#[tauri::command]
pub async fn playback_state(
    state: State<'_, AppStateHandle>,
) -> Result<PlaybackSnapshot, CommandError> {
    let handle = state.playback().clone();
    blocking(move || handle.snapshot()).await
}

/// Replaces the queue with one track and starts it.
#[tauri::command]
pub async fn playback_play_track(
    state: State<'_, AppStateHandle>,
    track_id: String,
) -> Result<PlaybackSnapshot, CommandError> {
    let tracks = resolve_tracks(state.inner(), &[track_id])?;
    let handle = state.playback().clone();
    blocking(move || {
        handle.request(PlaybackRequest::PlayQueue {
            tracks,
            start_index: 0,
        })
    })
    .await
}

/// Replaces the queue with a list and starts at `start_index`.
///
/// The frontend sends the ids it can see, so "play all" and "play this row"
/// share one command. Every id must resolve: a list containing a track that is
/// gone fails loudly instead of quietly playing a different one.
#[tauri::command]
pub async fn playback_play_tracks(
    state: State<'_, AppStateHandle>,
    track_ids: Vec<String>,
    start_index: Option<usize>,
) -> Result<PlaybackSnapshot, CommandError> {
    let tracks = resolve_tracks(state.inner(), &track_ids)?;
    let start_index = start_index.unwrap_or(0);
    if start_index >= tracks.len() {
        return Err(CommandError::invalid_input(
            "That queue position does not exist.",
        ));
    }

    let handle = state.playback().clone();
    blocking(move || {
        handle.request(PlaybackRequest::PlayQueue {
            tracks,
            start_index,
        })
    })
    .await
}

/// Starts an entry that is already in the queue.
#[tauri::command]
pub async fn playback_play_queue_index(
    state: State<'_, AppStateHandle>,
    index: usize,
) -> Result<PlaybackSnapshot, CommandError> {
    let handle = state.playback().clone();
    blocking(move || handle.request(PlaybackRequest::PlayQueueIndex { index })).await
}

#[tauri::command]
pub async fn playback_enqueue(
    state: State<'_, AppStateHandle>,
    track_ids: Vec<String>,
) -> Result<PlaybackSnapshot, CommandError> {
    let tracks = resolve_tracks(state.inner(), &track_ids)?;
    let handle = state.playback().clone();
    blocking(move || handle.request(PlaybackRequest::Enqueue { tracks })).await
}

#[tauri::command]
pub async fn playback_remove_from_queue(
    state: State<'_, AppStateHandle>,
    index: usize,
) -> Result<PlaybackSnapshot, CommandError> {
    let handle = state.playback().clone();
    blocking(move || handle.request(PlaybackRequest::RemoveFromQueue { index })).await
}

#[tauri::command]
pub async fn playback_clear_queue(
    state: State<'_, AppStateHandle>,
) -> Result<PlaybackSnapshot, CommandError> {
    let handle = state.playback().clone();
    blocking(move || handle.request(PlaybackRequest::ClearQueue)).await
}

#[tauri::command]
pub async fn playback_next(
    state: State<'_, AppStateHandle>,
) -> Result<PlaybackSnapshot, CommandError> {
    let handle = state.playback().clone();
    blocking(move || handle.request(PlaybackRequest::Next)).await
}

#[tauri::command]
pub async fn playback_previous(
    state: State<'_, AppStateHandle>,
) -> Result<PlaybackSnapshot, CommandError> {
    let handle = state.playback().clone();
    blocking(move || handle.request(PlaybackRequest::Previous)).await
}

#[tauri::command]
pub async fn playback_pause(
    state: State<'_, AppStateHandle>,
) -> Result<PlaybackSnapshot, CommandError> {
    let handle = state.playback().clone();
    blocking(move || handle.request(PlaybackRequest::Pause)).await
}

#[tauri::command]
pub async fn playback_resume(
    state: State<'_, AppStateHandle>,
) -> Result<PlaybackSnapshot, CommandError> {
    let handle = state.playback().clone();
    blocking(move || handle.request(PlaybackRequest::Resume)).await
}

#[tauri::command]
pub async fn playback_stop(
    state: State<'_, AppStateHandle>,
) -> Result<PlaybackSnapshot, CommandError> {
    let handle = state.playback().clone();
    blocking(move || handle.request(PlaybackRequest::Stop)).await
}

#[tauri::command]
pub async fn playback_seek(
    state: State<'_, AppStateHandle>,
    position_ms: u64,
) -> Result<PlaybackSnapshot, CommandError> {
    let handle = state.playback().clone();
    blocking(move || {
        handle.request(PlaybackRequest::Seek {
            position: Duration::from_millis(position_ms),
        })
    })
    .await
}

#[tauri::command]
pub async fn playback_set_volume(
    state: State<'_, AppStateHandle>,
    volume: f64,
) -> Result<PlaybackSnapshot, CommandError> {
    let handle = state.playback().clone();
    blocking(move || {
        handle.request(PlaybackRequest::SetVolume {
            volume: volume as f32,
        })
    })
    .await
}

#[tauri::command]
pub async fn playback_set_muted(
    state: State<'_, AppStateHandle>,
    muted: bool,
) -> Result<PlaybackSnapshot, CommandError> {
    let handle = state.playback().clone();
    blocking(move || handle.request(PlaybackRequest::SetMuted { muted })).await
}

/// Waits for the audio worker off the async runtime's worker threads, so a slow
/// device (or a decoder on a slow disk) never blocks the UI.
async fn blocking<T: Send + 'static>(
    operation: impl FnOnce() -> Result<T, PlaybackError> + Send + 'static,
) -> Result<T, CommandError> {
    tauri::async_runtime::spawn_blocking(operation)
        .await
        .map_err(|error| {
            CommandError::new(
                codes::ENGINE_UNAVAILABLE,
                format!("The audio engine stopped: {error}"),
            )
        })?
        .map_err(CommandError::from)
}

fn resolve_tracks(
    state: &AppStateHandle,
    track_ids: &[String],
) -> Result<Vec<PlayableTrack>, CommandError> {
    if track_ids.is_empty() {
        return Err(CommandError::invalid_input("No tracks were selected."));
    }

    state.with_storage(|storage| {
        let connection = storage.connection();
        let mut resolved = Vec::with_capacity(track_ids.len());

        for id in track_ids {
            let Some(track) = library_repo::track_by_id(connection, id)? else {
                return Err(CommandError::new(
                    codes::TRACK_NOT_FOUND,
                    "That track is no longer in the library.",
                ));
            };
            resolved.push(playable_track(track)?);
        }

        Ok(resolved)
    })
}

fn playable_track(track: Track) -> Result<PlayableTrack, CommandError> {
    if track.is_missing {
        let error = PlaybackError::track_missing(&track.title);
        return Err(CommandError::new(error.code, error.message));
    }

    let path = PathBuf::from(&track.file_path);

    if !is_playable_path(&path) {
        let format = path
            .extension()
            .and_then(|value| value.to_str())
            .map(str::to_ascii_uppercase)
            .unwrap_or_else(|| "this".to_string());
        let error = PlaybackError::unsupported_format(&track.title, &format);
        return Err(CommandError::new(error.code, error.message));
    }

    if !path.is_file() {
        let error = PlaybackError::track_unavailable(&track.title, "the file is not readable");
        return Err(CommandError::new(error.code, error.message));
    }

    Ok(PlayableTrack {
        id: track.id,
        path,
        title: track.title,
        artist_name: track.artist_name,
        album_title: track.album_title,
        duration_hint: track
            .duration_ms
            .filter(|value| *value > 0)
            .map(|value| Duration::from_millis(value as u64)),
        has_artwork: track.has_artwork,
        artwork_mime: track.artwork_mime,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(id: &str, file_name: &str, is_missing: bool) -> Track {
        Track {
            id: id.to_string(),
            title: "Midnight Drive".to_string(),
            artist_name: Some("Night Runner".to_string()),
            album_title: Some("Neon".to_string()),
            album_artist: None,
            duration_ms: Some(215_000),
            track_number: Some(1),
            disc_number: None,
            genre: None,
            release_year: None,
            format: None,
            bitrate_kbps: None,
            sample_rate_hz: None,
            file_path: std::env::temp_dir().join(file_name).display().to_string(),
            artwork_mime: None,
            has_artwork: false,
            is_missing,
            added_at: 0,
        }
    }

    #[test]
    fn a_track_marked_missing_is_rejected_with_its_own_code() {
        let error = playable_track(track("id", "gone.mp3", true)).expect_err("missing");
        assert_eq!(error.code, codes::TRACK_MISSING);
        assert!(error.message.contains("Midnight Drive"));
    }

    #[test]
    fn a_format_without_a_decoder_is_rejected_before_the_file_is_opened() {
        let error = playable_track(track("id", "sound.opus", false)).expect_err("unsupported");
        assert_eq!(error.code, codes::UNSUPPORTED_FORMAT);
        assert!(error.message.contains("OPUS"), "{}", error.message);
    }

    #[test]
    fn a_track_whose_file_vanished_is_reported_as_unavailable() {
        let error =
            playable_track(track("id", "sono-missing-file.mp3", false)).expect_err("file is gone");
        assert_eq!(error.code, codes::TRACK_UNAVAILABLE);
    }

    #[test]
    fn a_playable_track_keeps_the_library_id_and_the_duration_hint() {
        let name = format!("sono-playback-command-{}.mp3", std::process::id());
        let path = std::env::temp_dir().join(&name);
        std::fs::write(&path, b"not real audio").expect("write placeholder");

        let resolved = playable_track(track("track-id", &name, false)).expect("resolved");
        assert_eq!(resolved.id, "track-id");
        assert_eq!(resolved.duration_hint, Some(Duration::from_millis(215_000)));
        assert_eq!(resolved.title, "Midnight Drive");

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn resolution_keeps_the_artwork_metadata_so_the_player_can_show_the_cover() {
        let name = format!("sono-playback-artwork-{}.mp3", std::process::id());
        let path = std::env::temp_dir().join(&name);
        std::fs::write(&path, b"not real audio").expect("write placeholder");

        let mut source = track("track-id", &name, false);
        source.has_artwork = true;
        source.artwork_mime = Some("image/png".to_string());

        let resolved = playable_track(source).expect("resolved");
        assert!(resolved.has_artwork);
        assert_eq!(resolved.artwork_mime.as_deref(), Some("image/png"));

        let _ = std::fs::remove_file(&path);
    }
}
