//! The playback state machine.
//!
//! One `PlaybackSession` owns the queue, the loaded audio output, and the state
//! the UI sees. It has no threads, no channels, and no database: the worker in
//! `engine` calls `request` and `tick` from a single thread, in order, which is
//! what makes rapid commands and end-of-track events safe. Two things can never
//! happen at the same time here, so there is nothing to lock.

use std::time::Duration;

use super::output::AudioOutput;
use super::queue::Queue;
use super::volume::{SystemVolume, VolumeError, VolumeFactory};
use super::{
    codes, PlaybackError, PlaybackFailure, PlaybackRequest, PlaybackSnapshot, PlaybackStatus,
    VolumeSource,
};

/// Pressing Previous this far into a track restarts it instead of going back.
/// Below the threshold the user almost certainly meant "the previous track".
pub const PREVIOUS_RESTART_THRESHOLD: Duration = Duration::from_secs(3);

/// A system volume change smaller than this is rounding noise from Core Audio,
/// not something the user did, so it must not repaint the slider.
const VOLUME_EPSILON: f32 = 0.005;

/// How many idle ticks (250 ms each) to wait before looking for a system volume
/// control that was missing at start, so a device that appears later is found
/// without asking COM four times a second.
pub const VOLUME_PROBE_TICKS: u32 = 8;

type OutputFactory = Box<dyn FnMut() -> Result<Box<dyn AudioOutput>, PlaybackError> + Send>;

fn volume_failure(error: VolumeError) -> PlaybackError {
    PlaybackError::new(codes::AUDIO_DEVICE_UNAVAILABLE, error.to_string())
}

/// Called with every new snapshot, including the transient `loading` state, so a
/// slow file shows progress instead of a frozen player.
pub type StateObserver = Box<dyn FnMut(&PlaybackSnapshot) + Send>;

pub struct PlaybackSession {
    output: Option<Box<dyn AudioOutput>>,
    factory: OutputFactory,
    queue: Queue,
    status: PlaybackStatus,
    position: Duration,
    duration: Option<Duration>,
    volume: f32,
    muted: bool,
    error: Option<PlaybackError>,
    revision: u64,
    observer: Option<StateObserver>,
    /// Present when the platform exposes a master volume control.
    port: Option<Box<dyn SystemVolume>>,
    volume_factory: Option<VolumeFactory>,
    probe_ticks: u32,
}

impl PlaybackSession {
    /// `volume_factory` builds the platform master volume control. When it yields
    /// one, its level and mute state are adopted here and SONO drives Windows
    /// instead of applying its own gain. Adopting only ever reads: starting the
    /// application must never change the volume of the machine.
    pub fn new(factory: OutputFactory, volume_factory: Option<VolumeFactory>) -> Self {
        let mut session = Self {
            output: None,
            factory,
            queue: Queue::new(),
            status: PlaybackStatus::Idle,
            position: Duration::ZERO,
            duration: None,
            volume: 1.0,
            muted: false,
            error: None,
            revision: 0,
            observer: None,
            port: None,
            volume_factory,
            probe_ticks: 0,
        };
        session.adopt_system_volume();
        session
    }

    pub fn set_observer(&mut self, observer: StateObserver) {
        self.observer = Some(observer);
    }

    pub fn snapshot(&self) -> PlaybackSnapshot {
        let track = self.queue.current().map(|track| track.entry(self.duration));

        PlaybackSnapshot {
            revision: self.revision,
            status: self.status,
            track,
            position_ms: self.position.as_millis() as i64,
            duration_ms: self.duration.map(|value| value.as_millis() as i64),
            volume: self.volume,
            muted: self.muted,
            volume_source: self.volume_source(),
            queue: self
                .queue
                .items()
                .iter()
                .map(|entry| entry.entry(None))
                .collect(),
            queue_index: self.queue.current_index(),
            error: self.error.as_ref().map(PlaybackFailure::from),
        }
    }

    /// Applies one request. The returned snapshot is the state after the change,
    /// including when the request failed: a failure leaves the state at `Error`
    /// with the reason attached, and the error is also returned to the caller.
    pub fn request(&mut self, request: PlaybackRequest) -> Result<PlaybackSnapshot, PlaybackError> {
        match request {
            PlaybackRequest::Snapshot => Ok(self.snapshot()),
            PlaybackRequest::PlayQueue {
                tracks,
                start_index,
            } => {
                self.queue.replace(tracks, start_index)?;
                self.start_current()?;
                Ok(self.snapshot())
            }
            PlaybackRequest::PlayQueueIndex { index } => {
                self.queue.set_current(index)?;
                self.start_current()?;
                Ok(self.snapshot())
            }
            PlaybackRequest::Enqueue { tracks } => {
                let appended = self.queue.enqueue(tracks);
                // Selecting the first appended track keeps the queue usable: the
                // player then has something to resume without pretending to play.
                if self.queue.current_index().is_none() {
                    if let Some(index) = appended {
                        self.queue.set_current(index)?;
                    }
                }
                self.bump();
                Ok(self.snapshot())
            }
            PlaybackRequest::RemoveFromQueue { index } => {
                let removal = self.queue.remove(index)?;
                if removal.removed_current {
                    self.stop_output();
                    self.status = PlaybackStatus::Idle;
                    self.position = Duration::ZERO;
                    self.duration = None;
                    self.error = None;
                }
                self.bump();
                Ok(self.snapshot())
            }
            PlaybackRequest::ClearQueue => {
                self.queue.clear();
                self.stop_output();
                self.status = PlaybackStatus::Idle;
                self.position = Duration::ZERO;
                self.duration = None;
                self.error = None;
                self.bump();
                Ok(self.snapshot())
            }
            PlaybackRequest::Next => {
                match self.queue.next_index() {
                    Some(index) => {
                        self.queue.set_current(index)?;
                        self.start_current()?;
                    }
                    None => self.finish_current(),
                }
                Ok(self.snapshot())
            }
            PlaybackRequest::Previous => {
                if self.is_active() && self.position >= PREVIOUS_RESTART_THRESHOLD {
                    self.seek(Duration::ZERO)?;
                } else if let Some(index) = self.queue.previous_index() {
                    self.queue.set_current(index)?;
                    self.start_current()?;
                } else if self.is_active() {
                    self.seek(Duration::ZERO)?;
                } else {
                    return Err(PlaybackError::nothing_playing());
                }
                Ok(self.snapshot())
            }
            PlaybackRequest::Pause => {
                if self.status == PlaybackStatus::Playing {
                    if let Some(output) = self.output.as_mut() {
                        output.pause();
                    }
                    self.status = PlaybackStatus::Paused;
                    self.bump();
                }
                Ok(self.snapshot())
            }
            PlaybackRequest::Resume => {
                match self.status {
                    PlaybackStatus::Paused => {
                        let output = self.ensure_output()?;
                        output.play()?;
                        self.status = PlaybackStatus::Playing;
                        self.bump();
                    }
                    PlaybackStatus::Idle | PlaybackStatus::Ended | PlaybackStatus::Error => {
                        if self.queue.current().is_none() {
                            return Err(PlaybackError::nothing_playing());
                        }
                        self.start_current()?;
                    }
                    PlaybackStatus::Loading | PlaybackStatus::Playing => {}
                }
                Ok(self.snapshot())
            }
            PlaybackRequest::Stop => {
                self.stop_output();
                self.status = PlaybackStatus::Idle;
                self.position = Duration::ZERO;
                self.duration = self.queue.current().and_then(|track| track.duration_hint);
                self.error = None;
                self.bump();
                Ok(self.snapshot())
            }
            PlaybackRequest::Seek { position } => {
                if !self.is_active() {
                    return Err(PlaybackError::nothing_playing());
                }
                self.seek(position)?;
                Ok(self.snapshot())
            }
            PlaybackRequest::SetVolume { volume } => {
                if !volume.is_finite() {
                    return Err(PlaybackError::new(
                        codes::INVALID_INPUT,
                        "Volume must be a number between 0 and 1.",
                    ));
                }
                let volume = volume.clamp(0.0, 1.0);
                if let Some(port) = self.port.as_mut() {
                    // The endpoint refused the change, so the machine did not move
                    // and claiming otherwise would desynchronise the slider.
                    port.set_volume(volume).map_err(volume_failure)?;
                }
                self.volume = volume;
                self.apply_output_volume();
                // A drag sends many of these. The caller gets the new state in the
                // reply, so there is no reason to broadcast a snapshot per step.
                self.bump_quiet();
                Ok(self.snapshot())
            }
            PlaybackRequest::SetMuted { muted } => {
                if let Some(port) = self.port.as_mut() {
                    port.set_muted(muted).map_err(volume_failure)?;
                }
                self.muted = muted;
                self.apply_output_volume();
                self.bump_quiet();
                Ok(self.snapshot())
            }
            PlaybackRequest::Shutdown => {
                self.stop_output();
                self.output = None;
                self.status = PlaybackStatus::Idle;
                self.position = Duration::ZERO;
                self.bump();
                Ok(self.snapshot())
            }
        }
    }

    /// Samples the output and the system volume. Returns a snapshot only when
    /// something changed, so a paused or idle engine emits nothing and stays quiet
    /// on the CPU.
    pub fn tick(&mut self) -> Option<PlaybackSnapshot> {
        // Runs before the output check: the master volume changes even while SONO
        // is idle, and the user expects the slider to follow the machine.
        let volume_event = self.poll_system_volume();

        if self.output.is_none() {
            return volume_event;
        }

        if let Some(message) = self
            .output
            .as_mut()
            .and_then(|output| output.take_device_error())
        {
            // Drop the dead stream: the next play attempt opens a fresh one.
            self.output = None;
            self.status = PlaybackStatus::Error;
            self.error = Some(PlaybackError::device_unavailable(message));
            self.position = Duration::ZERO;
            self.bump();
            return Some(self.snapshot());
        }

        if self.status != PlaybackStatus::Playing {
            return volume_event;
        }

        let finished = self
            .output
            .as_ref()
            .is_some_and(|output| output.is_finished());

        if finished {
            // Advancing always changes the state, and both paths bump the revision
            // themselves, so no extra bump belongs here.
            self.advance_after_completion();
            return Some(self.snapshot());
        }

        let position = self
            .output
            .as_ref()
            .map(|output| output.position())
            .unwrap_or(self.position);
        let position = self.clamp_position(position);

        if position == self.position {
            return volume_event;
        }

        self.position = position;
        self.bump();
        Some(self.snapshot())
    }

    fn is_active(&self) -> bool {
        matches!(
            self.status,
            PlaybackStatus::Playing | PlaybackStatus::Paused
        )
    }

    fn volume_source(&self) -> VolumeSource {
        if self.port.is_some() {
            VolumeSource::System
        } else {
            VolumeSource::Internal
        }
    }

    /// The gain SONO applies to its own sink. In system mode the endpoint is the
    /// only gain stage, so the sink stays at unity and 50 % means 50 %.
    fn effective_volume(&self) -> f32 {
        match self.volume_source() {
            VolumeSource::System => 1.0,
            VolumeSource::Internal => {
                if self.muted {
                    0.0
                } else {
                    self.volume
                }
            }
        }
    }

    fn apply_output_volume(&mut self) {
        let effective = self.effective_volume();
        if let Some(output) = self.output.as_mut() {
            output.set_volume(effective);
        }
    }

    /// Adopts the system level and mute state. Reads only: SONO never writes a
    /// volume the user did not choose.
    fn adopt_system_volume(&mut self) {
        let Some(factory) = self.volume_factory.as_mut() else {
            return;
        };
        let Some(mut port) = factory() else {
            return;
        };
        let (volume, muted) = (port.volume(), port.muted());
        if let (Ok(volume), Ok(muted)) = (volume, muted) {
            self.volume = volume.clamp(0.0, 1.0);
            self.muted = muted;
            self.port = Some(port);
            self.apply_output_volume();
            if let Some(port) = self.port.as_ref() {
                // One line in the log, once, so a support report says which
                // control SONO took over and which it fell back to.
                eprintln!("[sono] system volume adopted from {}", port.describe());
            }
        }
    }

    /// Mirrors an external change (the Windows flyout, the media keys, another
    /// application) into the snapshot, and falls back to SONO's own gain if the
    /// endpoint disappears.
    fn poll_system_volume(&mut self) -> Option<PlaybackSnapshot> {
        // No factory means the platform never offers one: internal gain only.
        self.volume_factory.as_ref()?;

        if self.port.is_none() {
            self.probe_ticks = self.probe_ticks.saturating_add(1);
            if self.probe_ticks < VOLUME_PROBE_TICKS {
                return None;
            }
            self.probe_ticks = 0;
            self.adopt_system_volume();
            if self.port.is_some() {
                // The source changed from internal back to system.
                self.bump();
                return Some(self.snapshot());
            }
            return None;
        }

        let reading = self.port.as_mut().map(|port| (port.volume(), port.muted()));

        let (volume, muted) = match reading {
            Some((Ok(volume), Ok(muted))) => (volume.clamp(0.0, 1.0), muted),
            _ => {
                // Device unplugged, audio service stopped, endpoint gone. Keep the
                // level the user chose and go back to SONO's own gain so playback
                // keeps working instead of failing silently.
                self.port = None;
                self.apply_output_volume();
                self.bump();
                return Some(self.snapshot());
            }
        };

        if (volume - self.volume).abs() <= VOLUME_EPSILON && muted == self.muted {
            return None;
        }

        self.volume = volume;
        self.muted = muted;
        self.apply_output_volume();
        self.bump();
        Some(self.snapshot())
    }

    fn clamp_position(&self, position: Duration) -> Duration {
        match self.duration {
            Some(duration) => position.min(duration),
            None => position,
        }
    }

    fn seek(&mut self, position: Duration) -> Result<(), PlaybackError> {
        let position = self.clamp_position(position);
        let output = self.ensure_output()?;
        output.seek(position)?;
        self.position = position;
        self.bump();
        Ok(())
    }

    fn advance_after_completion(&mut self) {
        match self.queue.next_index() {
            Some(index) => {
                let started = self
                    .queue
                    .set_current(index)
                    .and_then(|()| self.start_current());
                if started.is_err() {
                    // `start_current` already moved the state to `Error` with the
                    // reason, so the UI can show why the next track did not play.
                }
            }
            None => self.finish_current(),
        }
    }

    fn finish_current(&mut self) {
        self.stop_output();
        self.status = PlaybackStatus::Ended;
        if let Some(duration) = self.duration {
            self.position = duration;
        }
        self.bump();
    }

    fn start_current(&mut self) -> Result<(), PlaybackError> {
        let Some(track) = self.queue.current().cloned() else {
            return Err(PlaybackError::nothing_playing());
        };

        self.status = PlaybackStatus::Loading;
        self.position = Duration::ZERO;
        self.duration = track.duration_hint;
        self.error = None;
        self.bump();

        let volume = self.effective_volume();
        let loaded = match self.ensure_output() {
            Ok(output) => match output.load(&track.path, &track.title) {
                Ok(loaded) => {
                    output.set_volume(volume);
                    output.play().map(|()| loaded)
                }
                Err(error) => Err(error),
            },
            Err(error) => Err(error),
        };

        match loaded {
            Ok(loaded) => {
                self.duration = loaded.duration.or(track.duration_hint);
                self.position = Duration::ZERO;
                self.status = PlaybackStatus::Playing;
                self.bump();
                Ok(())
            }
            Err(error) => {
                if let Some(output) = self.output.as_mut() {
                    output.stop();
                }
                self.status = PlaybackStatus::Error;
                self.position = Duration::ZERO;
                self.error = Some(error.clone());
                self.bump();
                Err(error)
            }
        }
    }

    fn stop_output(&mut self) {
        if let Some(output) = self.output.as_mut() {
            output.stop();
        }
    }

    fn ensure_output(&mut self) -> Result<&mut Box<dyn AudioOutput>, PlaybackError> {
        if self.output.is_none() {
            self.output = Some((self.factory)()?);
        }
        self.output
            .as_mut()
            .ok_or_else(PlaybackError::nothing_playing)
    }

    /// Bumps the revision without emitting: the command reply carries the state.
    fn bump_quiet(&mut self) {
        self.revision = self.revision.saturating_add(1);
    }

    fn bump(&mut self) {
        self.revision = self.revision.saturating_add(1);
        if self.observer.is_some() {
            let snapshot = self.snapshot();
            if let Some(observer) = self.observer.as_mut() {
                observer(&snapshot);
            }
        }
    }
}

/// Convenience for the tests and the engine: a track list from ids and paths.
#[cfg(test)]
pub fn test_tracks(count: usize) -> Vec<super::PlayableTrack> {
    (0..count)
        .map(|index| super::PlayableTrack {
            id: format!("track-{index}"),
            path: std::path::PathBuf::from(format!("/music/track-{index}.mp3")),
            title: format!("Track {index}"),
            artist_name: None,
            album_title: None,
            duration_hint: Some(Duration::from_secs(60)),
            has_artwork: false,
            artwork_mime: None,
        })
        .collect()
}
