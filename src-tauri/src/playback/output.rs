//! Audio output.
//!
//! `AudioOutput` is the seam between the playback state machine and the real
//! audio device. The only implementation is `RodioOutput`, which keeps one CPAL
//! output stream open (through rodio's `MixerDeviceSink`) and decodes files with
//! Symphonia. Tests use a fake implementation instead, so they never need a
//! sound card.

use std::fs::File;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rodio::decoder::DecoderError;
use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Source};

use super::PlaybackError;

/// File extensions SONO can decode with the codec features compiled in.
///
/// This is narrower than the importer's list on purpose: the importer accepts
/// every format a future decoder might handle, while playback only advertises
/// what it can actually decode today. Anything else fails with
/// `unsupported-format` instead of pretending.
pub const PLAYABLE_EXTENSIONS: &[&str] = &[
    "mp3", "flac", "wav", "aif", "aiff", "m4a", "mp4", "ogg", "oga",
];

/// True when the file extension is one the audio engine can decode.
pub fn is_playable_path(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase)
        .is_some_and(|extension| PLAYABLE_EXTENSIONS.contains(&extension.as_str()))
}

/// What the decoder reported after opening a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoadedAudio {
    /// Decoder duration. `None` when the container does not declare one.
    pub duration: Option<Duration>,
}

/// The audio device as the state machine sees it.
///
/// Implementations must be usable from the audio worker thread only; they are
/// never shared, so no method needs to be thread-safe.
pub trait AudioOutput: Send {
    fn load(&mut self, path: &Path, title: &str) -> Result<LoadedAudio, PlaybackError>;
    fn play(&mut self) -> Result<(), PlaybackError>;
    fn pause(&mut self);
    /// Stops and drops the current source. The device stays open.
    fn stop(&mut self);
    fn seek(&mut self, position: Duration) -> Result<(), PlaybackError>;
    fn position(&self) -> Duration;
    fn set_volume(&mut self, volume: f32);
    /// True once the current source has played to its end.
    fn is_finished(&self) -> bool;
    /// Returns a device-level failure reported by the platform since the last
    /// call. The engine turns it into an `audio-device-unavailable` state.
    fn take_device_error(&mut self) -> Option<String>;
}

/// rodio + CPAL implementation.
///
/// The stream is opened once and kept for the lifetime of this value. The engine
/// holds one for the whole session, so switching tracks never re-opens a device.
pub struct RodioOutput {
    // Field order matters for drop: the sink must outlive the player.
    sink: MixerDeviceSink,
    player: Player,
    duration: Option<Duration>,
    has_source: bool,
    device_error: Arc<Mutex<Option<String>>>,
}

impl RodioOutput {
    /// Opens the default output device, falling back to another configuration
    /// or device when the default one refuses to start.
    pub fn open() -> Result<Self, PlaybackError> {
        let device_error: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
        let flag = Arc::clone(&device_error);

        let builder = DeviceSinkBuilder::from_default_device()
            .map_err(PlaybackError::device_unavailable)?
            .with_error_callback(move |error| {
                if let Ok(mut slot) = flag.lock() {
                    *slot = Some(error.to_string());
                }
            });

        let mut sink = builder
            .open_sink_or_fallback()
            .map_err(PlaybackError::device_unavailable)?;
        sink.log_on_drop(false);

        let player = Player::connect_new(sink.mixer());

        let output = Self {
            sink,
            player,
            duration: None,
            has_source: false,
            device_error,
        };
        eprintln!("[sono] audio output opened: {}", output.describe());
        Ok(output)
    }

    /// Output configuration, for diagnostics.
    pub fn describe(&self) -> String {
        let config = self.sink.config();
        format!(
            "{} Hz, {} channels, {:?}",
            config.sample_rate(),
            config.channel_count(),
            config.sample_format()
        )
    }
}

impl AudioOutput for RodioOutput {
    fn load(&mut self, path: &Path, title: &str) -> Result<LoadedAudio, PlaybackError> {
        let file =
            File::open(path).map_err(|error| PlaybackError::track_unavailable(title, error))?;

        let decoder = Decoder::try_from(file).map_err(|error| match error {
            DecoderError::UnrecognizedFormat => {
                let format = path
                    .extension()
                    .and_then(|value| value.to_str())
                    .map(str::to_ascii_uppercase)
                    .unwrap_or_else(|| "this".to_string());
                PlaybackError::unsupported_format(title, &format)
            }
            other => {
                PlaybackError::playback_failed(format!("\"{title}\" could not be decoded: {other}"))
            }
        })?;

        let duration = decoder.total_duration();

        self.player.clear();
        self.player.append(decoder);
        self.has_source = true;
        self.duration = duration;

        Ok(LoadedAudio { duration })
    }

    fn play(&mut self) -> Result<(), PlaybackError> {
        if !self.has_source {
            return Err(PlaybackError::nothing_playing());
        }
        self.player.play();
        Ok(())
    }

    fn pause(&mut self) {
        self.player.pause();
    }

    fn stop(&mut self) {
        self.player.stop();
        self.player.clear();
        self.has_source = false;
        self.duration = None;
    }

    fn seek(&mut self, position: Duration) -> Result<(), PlaybackError> {
        if !self.has_source {
            return Err(PlaybackError::nothing_playing());
        }
        self.player
            .try_seek(position)
            .map_err(PlaybackError::seek_failed)
    }

    fn position(&self) -> Duration {
        self.player.get_pos()
    }

    fn set_volume(&mut self, volume: f32) {
        self.player.set_volume(volume);
    }

    fn is_finished(&self) -> bool {
        self.has_source && self.player.empty()
    }

    fn take_device_error(&mut self) -> Option<String> {
        self.device_error
            .lock()
            .ok()
            .and_then(|mut slot| slot.take())
    }
}

#[cfg(test)]
pub mod fake {
    //! Scriptable output used by the state-machine tests.
    //!
    //! Clones share one state, so a test can keep a handle while the session owns
    //! the `AudioOutput` trait object.

    use std::collections::VecDeque;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex, MutexGuard};
    use std::time::Duration;

    use super::{AudioOutput, LoadedAudio};
    use crate::playback::{codes, PlaybackError};

    #[derive(Debug)]
    pub struct FakeState {
        pub loaded: Vec<PathBuf>,
        pub log: Vec<String>,
        pub volume: f32,
        pub playing: bool,
        pub position: Duration,
        pub duration: Option<Duration>,
        pub finished: bool,
        pub device_error: Option<String>,
        pub load_errors: VecDeque<PlaybackError>,
        pub fail_open: Option<PlaybackError>,
        pub seekable: bool,
    }

    impl Default for FakeState {
        fn default() -> Self {
            Self {
                loaded: Vec::new(),
                log: Vec::new(),
                volume: 1.0,
                playing: false,
                position: Duration::ZERO,
                duration: None,
                finished: false,
                device_error: None,
                load_errors: VecDeque::new(),
                fail_open: None,
                seekable: true,
            }
        }
    }

    #[derive(Clone)]
    pub struct FakeOutput {
        inner: Arc<Mutex<FakeState>>,
    }

    impl Default for FakeOutput {
        fn default() -> Self {
            Self::new()
        }
    }

    impl FakeOutput {
        pub fn new() -> Self {
            Self {
                inner: Arc::new(Mutex::new(FakeState::default())),
            }
        }

        pub fn state(&self) -> MutexGuard<'_, FakeState> {
            self.inner.lock().expect("fake output state")
        }

        /// Simulates the decoder reaching the end of the current track.
        pub fn finish_track(&self) {
            let mut state = self.state();
            state.finished = true;
            state.playing = false;
            if let Some(duration) = state.duration {
                state.position = duration;
            }
        }

        pub fn advance(&self, by: Duration) {
            let mut state = self.state();
            if !state.playing || state.finished {
                return;
            }
            state.position += by;
            if let Some(duration) = state.duration {
                if state.position >= duration {
                    state.position = duration;
                    state.finished = true;
                }
            }
        }

        pub fn push_load_error(&self, error: PlaybackError) {
            self.state().load_errors.push_back(error);
        }

        pub fn set_device_error(&self, message: impl Into<String>) {
            self.state().device_error = Some(message.into());
        }

        pub fn log(&self) -> Vec<String> {
            self.state().log.clone()
        }
    }

    impl AudioOutput for FakeOutput {
        fn load(&mut self, path: &Path, _title: &str) -> Result<LoadedAudio, PlaybackError> {
            let mut state = self.state();
            if let Some(error) = state.load_errors.pop_front() {
                return Err(error);
            }
            state.log.push(format!("load {}", path.display()));
            state.loaded.push(path.to_path_buf());
            state.position = Duration::ZERO;
            state.finished = false;
            state.playing = false;
            state.duration = Some(Duration::from_secs(120));
            Ok(LoadedAudio {
                duration: state.duration,
            })
        }

        fn play(&mut self) -> Result<(), PlaybackError> {
            let mut state = self.state();
            if state.duration.is_none() {
                return Err(PlaybackError::new(
                    codes::NOTHING_PLAYING,
                    "fake: nothing loaded",
                ));
            }
            state.log.push("play".to_string());
            state.playing = true;
            state.finished = false;
            Ok(())
        }

        fn pause(&mut self) {
            let mut state = self.state();
            state.log.push("pause".to_string());
            state.playing = false;
        }

        fn stop(&mut self) {
            let mut state = self.state();
            state.log.push("stop".to_string());
            state.playing = false;
            state.finished = false;
            state.position = Duration::ZERO;
            state.duration = None;
        }

        fn seek(&mut self, position: Duration) -> Result<(), PlaybackError> {
            let mut state = self.state();
            if !state.seekable {
                return Err(PlaybackError::seek_failed("fake: not seekable"));
            }
            state.log.push(format!("seek {}", position.as_millis()));
            state.position = position;
            state.finished = false;
            Ok(())
        }

        fn position(&self) -> Duration {
            self.state().position
        }

        fn set_volume(&mut self, volume: f32) {
            let mut state = self.state();
            state.log.push(format!("volume {volume}"));
            state.volume = volume;
        }

        fn is_finished(&self) -> bool {
            self.state().finished
        }

        fn take_device_error(&mut self) -> Option<String> {
            self.state().device_error.take()
        }
    }
}
