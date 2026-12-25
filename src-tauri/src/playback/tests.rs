//! Playback tests.
//!
//! The state machine runs against `FakeOutput`, so queue behaviour, transitions,
//! and error handling are covered without a sound card. The decoder tests at the
//! bottom use a real generated WAV through the real rodio decoder: they prove
//! that decoding, duration reporting, and seeking work, but they cannot prove
//! that a device produces sound. Only the Windows checklist in
//! `docs/WINDOWS_PLAYBACK_CHECKLIST.md` can do that.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use rodio::{Decoder, Source};

use super::output::fake::FakeOutput;
use super::output::{is_playable_path, AudioOutput};
use super::session::{
    test_tracks, PlaybackSession, PREVIOUS_RESTART_THRESHOLD, VOLUME_PROBE_TICKS,
};
use super::volume::{SystemVolume, VolumeError, VolumeFactory};
use super::{
    codes, PlaybackError, PlaybackRequest, PlaybackSnapshot, PlaybackStatus, VolumeSource,
};

fn session() -> (PlaybackSession, FakeOutput) {
    let fake = FakeOutput::new();
    let for_factory = fake.clone();

    let factory = Box::new(move || -> Result<Box<dyn AudioOutput>, PlaybackError> {
        if let Some(error) = for_factory.state().fail_open.take() {
            return Err(error);
        }
        Ok(Box::new(for_factory.clone()))
    });

    (PlaybackSession::new(factory, None), fake)
}

/// Shared state for the fake system volume control.
#[derive(Default)]
struct FakeVolumeState {
    volume: f32,
    muted: bool,
    present: bool,
    failing: bool,
    writes: Vec<f32>,
    mute_writes: Vec<bool>,
}

#[derive(Clone, Default)]
struct FakeVolume {
    state: Arc<Mutex<FakeVolumeState>>,
}

impl std::fmt::Debug for FakeVolume {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("FakeVolume")
    }
}

impl FakeVolume {
    fn new(volume: f32, muted: bool) -> Self {
        let fake = Self::default();
        {
            let mut state = fake.state();
            state.volume = volume;
            state.muted = muted;
            state.present = true;
        }
        fake
    }

    fn state(&self) -> MutexGuard<'_, FakeVolumeState> {
        self.state.lock().expect("fake volume lock")
    }

    /// The user moved the Windows flyout, or another application did.
    fn external(&self, volume: f32, muted: bool) {
        let mut state = self.state();
        state.volume = volume;
        state.muted = muted;
    }

    /// The device went away: every call now fails until it comes back.
    fn detach(&self) {
        self.state().failing = true;
    }

    fn reveal(&self) {
        self.state().present = true;
    }

    fn writes(&self) -> Vec<f32> {
        self.state().writes.clone()
    }

    fn mute_writes(&self) -> Vec<bool> {
        self.state().mute_writes.clone()
    }
}

impl SystemVolume for FakeVolume {
    fn volume(&mut self) -> Result<f32, VolumeError> {
        let state = self.state();
        if state.failing {
            return Err(VolumeError::new("the endpoint is gone"));
        }
        Ok(state.volume)
    }

    fn set_volume(&mut self, volume: f32) -> Result<(), VolumeError> {
        let mut state = self.state();
        if state.failing {
            return Err(VolumeError::new("the endpoint is gone"));
        }
        state.volume = volume;
        state.writes.push(volume);
        Ok(())
    }

    fn muted(&mut self) -> Result<bool, VolumeError> {
        let state = self.state();
        if state.failing {
            return Err(VolumeError::new("the endpoint is gone"));
        }
        Ok(state.muted)
    }

    fn set_muted(&mut self, muted: bool) -> Result<(), VolumeError> {
        let mut state = self.state();
        if state.failing {
            return Err(VolumeError::new("the endpoint is gone"));
        }
        state.muted = muted;
        state.mute_writes.push(muted);
        Ok(())
    }

    fn describe(&self) -> String {
        "fake endpoint".to_string()
    }
}

/// A session that drives the fake system control, plus both fakes.
fn system_session(volume: f32, muted: bool) -> (PlaybackSession, FakeOutput, FakeVolume) {
    system_session_with(volume, muted, true)
}

/// `present: false` models a machine where Core Audio has no endpoint yet.
fn system_session_with(
    volume: f32,
    muted: bool,
    present: bool,
) -> (PlaybackSession, FakeOutput, FakeVolume) {
    let output = FakeOutput::new();
    let for_output = output.clone();
    let output_factory = Box::new(move || -> Result<Box<dyn AudioOutput>, PlaybackError> {
        Ok(Box::new(for_output.clone()))
    });

    let control = FakeVolume::new(volume, muted);
    control.state().present = present;
    let for_control = control.clone();
    let volume_factory: VolumeFactory = Box::new(move || {
        if for_control.state().present {
            Some(Box::new(for_control.clone()) as Box<dyn SystemVolume>)
        } else {
            None
        }
    });

    (
        PlaybackSession::new(output_factory, Some(volume_factory)),
        output,
        control,
    )
}

fn play(session: &mut PlaybackSession, tracks: usize, start_index: usize) -> PlaybackSnapshot {
    session
        .request(PlaybackRequest::PlayQueue {
            tracks: test_tracks(tracks),
            start_index,
        })
        .expect("start playback")
}

#[test]
fn playing_a_track_starts_it_and_reports_the_decoded_duration() {
    let (mut session, fake) = session();
    let snapshot = play(&mut session, 1, 0);

    assert_eq!(snapshot.status, PlaybackStatus::Playing);
    assert_eq!(snapshot.queue_index, Some(0));
    assert_eq!(
        snapshot.track.as_ref().map(|track| track.track_id.as_str()),
        Some("track-0")
    );
    assert_eq!(snapshot.position_ms, 0);
    assert_eq!(snapshot.duration_ms, Some(120_000));
    assert_eq!(
        fake.log(),
        vec!["load /music/track-0.mp3", "volume 1", "play"]
    );
    assert!(fake.state().playing);
}

#[test]
fn the_queue_can_start_at_any_index() {
    let (mut session, _fake) = session();
    let snapshot = play(&mut session, 3, 2);

    assert_eq!(snapshot.queue.len(), 3);
    assert_eq!(snapshot.queue_index, Some(2));
    assert_eq!(
        snapshot.track.as_ref().map(|track| track.track_id.as_str()),
        Some("track-2")
    );
}

#[test]
fn pause_and_resume_do_not_reload_the_track() {
    let (mut session, fake) = session();
    play(&mut session, 1, 0);

    let paused = session.request(PlaybackRequest::Pause).expect("pause");
    assert_eq!(paused.status, PlaybackStatus::Paused);
    assert!(!fake.state().playing);

    let resumed = session.request(PlaybackRequest::Resume).expect("resume");
    assert_eq!(resumed.status, PlaybackStatus::Playing);
    assert_eq!(fake.state().loaded.len(), 1, "resume must not decode again");
}

#[test]
fn pausing_twice_is_harmless() {
    let (mut session, _fake) = session();
    play(&mut session, 1, 0);

    session.request(PlaybackRequest::Pause).expect("pause");
    let again = session
        .request(PlaybackRequest::Pause)
        .expect("pause again");
    assert_eq!(again.status, PlaybackStatus::Paused);
}

#[test]
fn stop_returns_to_idle_and_keeps_the_selection() {
    let (mut session, fake) = session();
    play(&mut session, 2, 1);

    let stopped = session.request(PlaybackRequest::Stop).expect("stop");
    assert_eq!(stopped.status, PlaybackStatus::Idle);
    assert_eq!(stopped.position_ms, 0);
    assert_eq!(stopped.queue_index, Some(1));
    assert_eq!(stopped.queue.len(), 2);
    assert!(!fake.state().playing);
}

#[test]
fn resume_after_stop_starts_the_selected_track_again() {
    let (mut session, fake) = session();
    play(&mut session, 2, 1);
    session.request(PlaybackRequest::Stop).expect("stop");

    let resumed = session.request(PlaybackRequest::Resume).expect("resume");
    assert_eq!(resumed.status, PlaybackStatus::Playing);
    assert_eq!(fake.state().loaded.len(), 2);
}

#[test]
fn resume_with_an_empty_queue_is_an_error() {
    let (mut session, _fake) = session();
    let error = session
        .request(PlaybackRequest::Resume)
        .expect_err("nothing to resume");
    assert_eq!(error.code, codes::NOTHING_PLAYING);
}

#[test]
fn next_advances_and_previous_goes_back() {
    let (mut session, _fake) = session();
    play(&mut session, 3, 0);

    let next = session.request(PlaybackRequest::Next).expect("next");
    assert_eq!(next.queue_index, Some(1));
    assert_eq!(next.status, PlaybackStatus::Playing);

    let previous = session
        .request(PlaybackRequest::Previous)
        .expect("previous");
    assert_eq!(previous.queue_index, Some(0));
}

#[test]
fn next_on_the_last_track_ends_playback() {
    let (mut session, _fake) = session();
    play(&mut session, 2, 1);

    let snapshot = session.request(PlaybackRequest::Next).expect("next");
    assert_eq!(snapshot.status, PlaybackStatus::Ended);
    assert_eq!(snapshot.queue_index, Some(1));
    assert_eq!(snapshot.position_ms, 120_000);
}

#[test]
fn previous_restarts_the_track_once_it_has_played_past_the_threshold() {
    let (mut session, fake) = session();
    play(&mut session, 3, 1);

    fake.advance(PREVIOUS_RESTART_THRESHOLD + Duration::from_secs(2));
    let _ = session.tick();

    let snapshot = session
        .request(PlaybackRequest::Previous)
        .expect("previous");
    assert_eq!(snapshot.queue_index, Some(1), "the track must not change");
    assert_eq!(snapshot.position_ms, 0);
    assert_eq!(snapshot.status, PlaybackStatus::Playing);
}

#[test]
fn previous_within_the_threshold_goes_to_the_earlier_track() {
    let (mut session, fake) = session();
    play(&mut session, 3, 1);

    fake.advance(Duration::from_millis(900));
    let _ = session.tick();

    let snapshot = session
        .request(PlaybackRequest::Previous)
        .expect("previous");
    assert_eq!(snapshot.queue_index, Some(0));
    assert_eq!(snapshot.position_ms, 0);
}

#[test]
fn previous_on_the_first_track_restarts_it() {
    let (mut session, fake) = session();
    play(&mut session, 2, 0);

    fake.advance(Duration::from_millis(400));
    let _ = session.tick();

    let snapshot = session
        .request(PlaybackRequest::Previous)
        .expect("previous");
    assert_eq!(snapshot.queue_index, Some(0));
    assert_eq!(snapshot.position_ms, 0);
}

#[test]
fn the_end_of_a_track_advances_to_the_next_one() {
    let (mut session, fake) = session();
    play(&mut session, 3, 0);

    fake.finish_track();
    let snapshot = session.tick().expect("completion is reported");

    assert_eq!(snapshot.status, PlaybackStatus::Playing);
    assert_eq!(snapshot.queue_index, Some(1));
    assert_eq!(
        snapshot.track.as_ref().map(|track| track.track_id.as_str()),
        Some("track-1")
    );
    assert_eq!(snapshot.position_ms, 0);
}

#[test]
fn the_end_of_the_last_track_ends_playback() {
    let (mut session, fake) = session();
    play(&mut session, 2, 1);

    fake.finish_track();
    let snapshot = session.tick().expect("completion is reported");

    assert_eq!(snapshot.status, PlaybackStatus::Ended);
    assert_eq!(snapshot.queue_index, Some(1));
    assert_eq!(snapshot.position_ms, 120_000);

    assert!(session.tick().is_none(), "an ended session stays quiet");
}

#[test]
fn completion_is_reported_once() {
    let (mut session, fake) = session();
    play(&mut session, 2, 0);

    fake.finish_track();
    assert!(session.tick().is_some());
    assert!(
        session.tick().is_none(),
        "the same completion must not advance twice"
    );
    assert_eq!(session.snapshot().queue_index, Some(1));
}

#[test]
fn seek_clamps_to_the_track_duration() {
    let (mut session, fake) = session();
    play(&mut session, 1, 0);

    let snapshot = session
        .request(PlaybackRequest::Seek {
            position: Duration::from_secs(600),
        })
        .expect("seek past the end");

    assert_eq!(snapshot.position_ms, 120_000);
    assert_eq!(fake.state().position, Duration::from_secs(120));

    let snapshot = session
        .request(PlaybackRequest::Seek {
            position: Duration::from_secs(30),
        })
        .expect("seek inside the track");
    assert_eq!(snapshot.position_ms, 30_000);
}

#[test]
fn seek_before_a_track_is_loaded_is_an_error() {
    let (mut session, _fake) = session();
    let error = session
        .request(PlaybackRequest::Seek {
            position: Duration::from_secs(1),
        })
        .expect_err("nothing loaded");
    assert_eq!(error.code, codes::NOTHING_PLAYING);
}

#[test]
fn a_seek_failure_keeps_the_track_playing() {
    let (mut session, fake) = session();
    play(&mut session, 1, 0);
    fake.state().seekable = false;

    let error = session
        .request(PlaybackRequest::Seek {
            position: Duration::from_secs(5),
        })
        .expect_err("not seekable");
    assert_eq!(error.code, codes::SEEK_FAILED);
    assert_eq!(session.snapshot().status, PlaybackStatus::Playing);
}

#[test]
fn volume_is_clamped_to_the_unit_range() {
    let (mut session, fake) = session();
    play(&mut session, 1, 0);

    let quiet = session
        .request(PlaybackRequest::SetVolume { volume: -2.0 })
        .expect("clamp low");
    assert_eq!(quiet.volume, 0.0);

    let loud = session
        .request(PlaybackRequest::SetVolume { volume: 4.0 })
        .expect("clamp high");
    assert_eq!(loud.volume, 1.0);

    let half = session
        .request(PlaybackRequest::SetVolume { volume: 0.5 })
        .expect("set volume");
    assert_eq!(half.volume, 0.5);
    assert_eq!(fake.state().volume, 0.5);
}

#[test]
fn a_non_finite_volume_is_rejected() {
    let (mut session, _fake) = session();
    let error = session
        .request(PlaybackRequest::SetVolume { volume: f32::NAN })
        .expect_err("NaN is not a volume");
    assert_eq!(error.code, codes::INVALID_INPUT);
}

#[test]
fn mute_silences_the_output_and_restores_the_previous_volume() {
    let (mut session, fake) = session();
    play(&mut session, 1, 0);
    session
        .request(PlaybackRequest::SetVolume { volume: 0.4 })
        .expect("set volume");

    let muted = session
        .request(PlaybackRequest::SetMuted { muted: true })
        .expect("mute");
    assert!(muted.muted);
    assert_eq!(muted.volume, 0.4, "the chosen volume is remembered");
    assert_eq!(fake.state().volume, 0.0);

    let unmuted = session
        .request(PlaybackRequest::SetMuted { muted: false })
        .expect("unmute");
    assert_eq!(fake.state().volume, 0.4);
    assert_eq!(unmuted.volume, 0.4);
}

#[test]
fn volume_applies_to_the_next_track() {
    let (mut session, fake) = session();
    session
        .request(PlaybackRequest::SetVolume { volume: 0.25 })
        .expect("set volume");
    play(&mut session, 2, 0);

    assert_eq!(fake.state().volume, 0.25);
}

#[test]
fn a_reopened_device_keeps_the_volume_the_user_chose() {
    // The UI shows `volume` from the snapshot, so a device that reopens at full
    // volume would leave the slider and the speakers disagreeing.
    let (mut session, fake) = session();
    play(&mut session, 1, 0);
    session
        .request(PlaybackRequest::SetVolume { volume: 0.25 })
        .expect("set volume");

    session
        .request(PlaybackRequest::Shutdown)
        .expect("release the device");
    assert_eq!(fake.state().volume, 0.25, "the chosen volume is remembered");

    let snapshot = play(&mut session, 1, 0);
    assert_eq!(snapshot.volume, 0.25);
    assert_eq!(
        fake.state().volume,
        0.25,
        "a fresh output starts at the chosen volume"
    );
    assert!(fake.state().playing);
}

#[test]
fn starting_with_a_system_control_adopts_it_and_never_writes() {
    let (session, output, control) = system_session(0.3, true);
    let snapshot = session.snapshot();

    assert_eq!(snapshot.volume_source, VolumeSource::System);
    assert_eq!(snapshot.volume, 0.3, "the Windows level is what SONO shows");
    assert!(snapshot.muted, "the Windows mute state is adopted too");
    assert!(
        control.writes().is_empty(),
        "starting SONO must not move the volume of the machine"
    );
    assert!(control.mute_writes().is_empty());
    assert_eq!(
        output.state().volume,
        1.0,
        "the sink stays at unity inside a bar"
    );
}

#[test]
fn setting_the_volume_moves_the_system_and_keeps_the_sink_at_unity() {
    let (mut session, output, control) = system_session(0.5, false);
    play(&mut session, 1, 0);

    let snapshot = session
        .request(PlaybackRequest::SetVolume { volume: 0.42 })
        .expect("set volume");

    assert_eq!(
        control.state().volume,
        0.42,
        "Windows moved with the slider"
    );
    assert_eq!(snapshot.volume, 0.42);
    // Applying 0.42 to the sink as well would make 42 % sound like 17 %.
    assert_eq!(output.state().volume, 1.0);
}

#[test]
fn the_system_volume_is_clamped_before_it_reaches_windows() {
    let (mut session, _output, control) = system_session(0.5, false);

    let loud = session
        .request(PlaybackRequest::SetVolume { volume: 4.0 })
        .expect("set volume");
    assert_eq!(control.state().volume, 1.0);
    assert_eq!(loud.volume, 1.0);

    let quiet = session
        .request(PlaybackRequest::SetVolume { volume: -1.0 })
        .expect("set volume");
    assert_eq!(control.state().volume, 0.0);
    assert_eq!(quiet.volume, 0.0);
}

#[test]
fn muting_moves_the_system_endpoint_and_reports_it() {
    let (mut session, output, control) = system_session(0.6, false);
    play(&mut session, 1, 0);

    let muted = session
        .request(PlaybackRequest::SetMuted { muted: true })
        .expect("mute");
    assert!(control.state().muted);
    assert!(muted.muted);
    assert_eq!(control.mute_writes(), vec![true]);
    assert_eq!(
        output.state().volume,
        1.0,
        "the endpoint silences the machine; the sink must not silence it twice"
    );

    let unmuted = session
        .request(PlaybackRequest::SetMuted { muted: false })
        .expect("unmute");
    assert!(!control.state().muted);
    assert!(!unmuted.muted);
    assert_eq!(unmuted.volume, 0.6, "the level survived the mute");
}

#[test]
fn an_external_change_reaches_the_snapshot_on_the_next_tick() {
    let (mut session, _output, control) = system_session(0.5, false);
    play(&mut session, 1, 0);

    // The user moved the Windows flyout, or another application did.
    control.external(0.75, true);
    let event = session
        .tick()
        .expect("an external change must be published");

    assert_eq!(event.volume, 0.75, "SONO follows the machine");
    assert!(event.muted);
    assert!(
        control.writes().is_empty(),
        "mirroring a change must not echo it back"
    );
}

#[test]
fn a_change_smaller_than_the_epsilon_does_not_repaint() {
    let (mut session, _output, control) = system_session(0.5, false);
    control.external(0.502, false);

    assert!(
        session.tick().is_none(),
        "Core Audio rounding is not a user action"
    );
}

#[test]
fn losing_the_endpoint_falls_back_to_sonos_own_gain() {
    let (mut session, output, control) = system_session(0.4, false);
    play(&mut session, 1, 0);

    control.detach();
    let event = session.tick().expect("the fallback must be published");
    assert_eq!(event.volume_source, VolumeSource::Internal);
    assert_eq!(
        output.state().volume,
        0.4,
        "the level the user chose now comes from the sink, so loudness holds"
    );

    let snapshot = session
        .request(PlaybackRequest::SetVolume { volume: 0.7 })
        .expect("the fallback still changes the volume");
    assert_eq!(snapshot.volume, 0.7);
    assert_eq!(output.state().volume, 0.7);
}

#[test]
fn a_system_control_that_appears_later_is_adopted() {
    let (mut session, _output, control) = system_session_with(0.25, false, false);

    assert_eq!(
        session.snapshot().volume_source,
        VolumeSource::Internal,
        "no control at start means SONO keeps its own gain"
    );

    // The device showed up; the session looks for one every few ticks.
    control.reveal();
    let mut event = None;
    for _ in 0..VOLUME_PROBE_TICKS {
        event = session.tick().or(event);
    }
    let event = event.expect("adopting the new source must be published");

    assert_eq!(event.volume_source, VolumeSource::System);
    assert_eq!(event.volume, 0.25);
    assert!(
        control.writes().is_empty(),
        "adopting reads the machine, it does not write to it"
    );
}

#[test]
fn removing_the_current_track_stops_playback() {
    let (mut session, fake) = session();
    play(&mut session, 3, 1);

    let snapshot = session
        .request(PlaybackRequest::RemoveFromQueue { index: 1 })
        .expect("remove current");

    assert_eq!(snapshot.status, PlaybackStatus::Idle);
    assert_eq!(snapshot.queue.len(), 2);
    assert_eq!(snapshot.queue_index, None);
    assert!(!fake.state().playing);
}

#[test]
fn removing_another_track_keeps_playing() {
    let (mut session, fake) = session();
    play(&mut session, 3, 1);

    let snapshot = session
        .request(PlaybackRequest::RemoveFromQueue { index: 0 })
        .expect("remove earlier");

    assert_eq!(snapshot.status, PlaybackStatus::Playing);
    assert_eq!(snapshot.queue_index, Some(0));
    assert!(fake.state().playing);
}

#[test]
fn removing_a_missing_index_is_an_error() {
    let (mut session, _fake) = session();
    play(&mut session, 1, 0);

    let error = session
        .request(PlaybackRequest::RemoveFromQueue { index: 9 })
        .expect_err("no such entry");
    assert_eq!(error.code, codes::INVALID_QUEUE_INDEX);
    assert_eq!(session.snapshot().queue.len(), 1);
}

#[test]
fn clearing_the_queue_stops_playback() {
    let (mut session, fake) = session();
    play(&mut session, 3, 0);

    let snapshot = session.request(PlaybackRequest::ClearQueue).expect("clear");
    assert_eq!(snapshot.status, PlaybackStatus::Idle);
    assert!(snapshot.queue.is_empty());
    assert_eq!(snapshot.queue_index, None);
    assert_eq!(snapshot.track, None);
    assert!(!fake.state().playing);
}

#[test]
fn enqueue_appends_without_changing_the_current_track() {
    let (mut session, _fake) = session();
    play(&mut session, 1, 0);

    let snapshot = session
        .request(PlaybackRequest::Enqueue {
            tracks: test_tracks(2),
        })
        .expect("enqueue");

    assert_eq!(snapshot.queue.len(), 3);
    assert_eq!(snapshot.queue_index, Some(0));
}

#[test]
fn playing_a_queue_index_selects_and_starts_it() {
    let (mut session, fake) = session();
    play(&mut session, 3, 0);

    let snapshot = session
        .request(PlaybackRequest::PlayQueueIndex { index: 2 })
        .expect("play index");
    assert_eq!(snapshot.queue_index, Some(2));
    assert_eq!(snapshot.status, PlaybackStatus::Playing);
    assert_eq!(fake.state().loaded.len(), 2);
}

#[test]
fn a_rapid_command_burst_ends_in_a_consistent_state() {
    let (mut session, fake) = session();
    play(&mut session, 3, 0);

    session.request(PlaybackRequest::Next).expect("next");
    session.request(PlaybackRequest::Next).expect("next");
    session
        .request(PlaybackRequest::Previous)
        .expect("previous");
    session.request(PlaybackRequest::Pause).expect("pause");
    session.request(PlaybackRequest::Resume).expect("resume");
    session.request(PlaybackRequest::Pause).expect("pause");

    let snapshot = session.snapshot();
    assert_eq!(snapshot.status, PlaybackStatus::Paused);
    assert_eq!(snapshot.queue_index, Some(1));
    assert_eq!(snapshot.queue.len(), 3);
    assert!(!fake.state().playing);
}

#[test]
fn a_load_failure_reports_the_reason_and_keeps_the_queue() {
    let (mut session, fake) = session();
    fake.push_load_error(PlaybackError::track_unavailable(
        "Track 0",
        "permission denied",
    ));

    let error = session
        .request(PlaybackRequest::PlayQueue {
            tracks: test_tracks(2),
            start_index: 0,
        })
        .expect_err("the file cannot be read");

    assert_eq!(error.code, codes::TRACK_UNAVAILABLE);
    let snapshot = session.snapshot();
    assert_eq!(snapshot.status, PlaybackStatus::Error);
    assert_eq!(snapshot.queue.len(), 2);
    assert_eq!(
        snapshot.error.as_ref().map(|failure| failure.code.as_str()),
        Some(codes::TRACK_UNAVAILABLE)
    );
}

#[test]
fn a_failed_track_can_be_retried_after_the_problem_is_fixed() {
    let (mut session, fake) = session();
    fake.push_load_error(PlaybackError::playback_failed("truncated stream"));

    let _ = session.request(PlaybackRequest::PlayQueue {
        tracks: test_tracks(1),
        start_index: 0,
    });
    assert_eq!(session.snapshot().status, PlaybackStatus::Error);

    let snapshot = session.request(PlaybackRequest::Resume).expect("retry");
    assert_eq!(snapshot.status, PlaybackStatus::Playing);
    assert!(snapshot.error.is_none());
}

#[test]
fn a_device_that_cannot_open_is_reported_without_crashing() {
    let (mut session, fake) = session();
    fake.state().fail_open = Some(PlaybackError::device_unavailable("no default device"));

    let error = session
        .request(PlaybackRequest::PlayQueue {
            tracks: test_tracks(1),
            start_index: 0,
        })
        .expect_err("the device is gone");

    assert_eq!(error.code, codes::AUDIO_DEVICE_UNAVAILABLE);
    assert_eq!(session.snapshot().status, PlaybackStatus::Error);
}

#[test]
fn losing_the_device_mid_track_moves_to_error_and_a_retry_reopens_it() {
    let (mut session, fake) = session();
    play(&mut session, 2, 0);

    fake.set_device_error("device removed");
    let snapshot = session.tick().expect("device loss is reported");

    assert_eq!(snapshot.status, PlaybackStatus::Error);
    assert_eq!(
        snapshot.error.as_ref().map(|failure| failure.code.as_str()),
        Some(codes::AUDIO_DEVICE_UNAVAILABLE)
    );

    let retried = session.request(PlaybackRequest::Resume).expect("reopen");
    assert_eq!(retried.status, PlaybackStatus::Playing);
}

#[test]
fn tick_reports_position_changes_while_playing() {
    let (mut session, fake) = session();
    play(&mut session, 1, 0);

    assert!(session.tick().is_none(), "no movement, no event");

    fake.advance(Duration::from_millis(500));
    let snapshot = session.tick().expect("position changed");
    assert_eq!(snapshot.position_ms, 500);

    assert!(session.tick().is_none(), "the same position is not re-sent");
}

#[test]
fn tick_stays_quiet_while_paused() {
    let (mut session, fake) = session();
    play(&mut session, 1, 0);
    session.request(PlaybackRequest::Pause).expect("pause");

    fake.state().position = Duration::from_secs(10);
    assert!(session.tick().is_none());
}

#[test]
fn every_change_increases_the_revision() {
    let (mut session, _fake) = session();
    let first = play(&mut session, 2, 0).revision;
    let second = session
        .request(PlaybackRequest::Pause)
        .expect("pause")
        .revision;
    let third = session
        .request(PlaybackRequest::Resume)
        .expect("resume")
        .revision;

    assert!(first < second && second < third);
}

#[test]
fn the_snapshot_reports_the_queue_for_the_ui() {
    let (mut session, _fake) = session();
    let snapshot = play(&mut session, 2, 0);

    let titles: Vec<&str> = snapshot
        .queue
        .iter()
        .map(|entry| entry.title.as_str())
        .collect();
    assert_eq!(titles, ["Track 0", "Track 1"]);
}

#[test]
fn shutdown_stops_the_output() {
    let (mut session, fake) = session();
    play(&mut session, 1, 0);

    let snapshot = session
        .request(PlaybackRequest::Shutdown)
        .expect("shutdown");
    assert_eq!(snapshot.status, PlaybackStatus::Idle);
    assert!(!fake.state().playing);
    assert!(session.tick().is_none());
}

// --- format gating -------------------------------------------------------

#[test]
fn playable_extensions_cover_the_compiled_decoders() {
    for name in [
        "a.mp3", "a.FLAC", "a.wav", "a.aiff", "a.m4a", "a.mp4", "a.ogg", "a.oga",
    ] {
        assert!(
            is_playable_path(Path::new(name)),
            "{name} should be playable"
        );
    }
    for name in [
        "a.opus", "a.ape", "a.wv", "a.mpc", "a.spx", "a.aac", "a.txt",
    ] {
        assert!(!is_playable_path(Path::new(name)), "{name} has no decoder");
    }
}

// --- real decoder --------------------------------------------------------

const SAMPLE_RATE: u32 = 44_100;
const FRAMES_PER_SECOND: u32 = SAMPLE_RATE;

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        use std::sync::atomic::{AtomicU32, Ordering};
        static COUNTER: AtomicU32 = AtomicU32::new(0);

        let unique = COUNTER.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!(
            "sono-playback-{label}-{}-{unique}",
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
fn write_wav(path: &Path, seconds: u32) {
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

    std::fs::write(path, bytes).expect("write wav");
}

#[test]
fn the_real_decoder_reads_a_generated_wav() {
    let directory = TempDir::new("decode");
    let path = directory.join("tone.wav");
    write_wav(&path, 2);

    let file = std::fs::File::open(&path).expect("open wav");
    let decoder = Decoder::try_from(file).expect("decode wav");
    let duration = decoder.total_duration().expect("duration");

    assert!(
        (duration.as_secs_f64() - 2.0).abs() < 0.05,
        "duration was {duration:?}"
    );
}

#[test]
fn the_real_decoder_seeks_inside_a_generated_wav() {
    let directory = TempDir::new("seek");
    let path = directory.join("tone.wav");
    write_wav(&path, 3);

    let file = std::fs::File::open(&path).expect("open wav");
    let mut decoder = Decoder::try_from(file).expect("decode wav");

    decoder
        .try_seek(Duration::from_millis(1_500))
        .expect("seek into the track");
    let mut produced = 0usize;
    for sample in decoder.by_ref().take(2_000) {
        produced += 1;
        assert!(sample.is_finite());
    }
    assert_eq!(produced, 2_000, "seeking must keep the decoder usable");
}

#[test]
fn corrupt_audio_is_reported_as_a_decode_error() {
    let directory = TempDir::new("corrupt");
    let path = directory.join("broken.mp3");
    let mut file = std::fs::File::create(&path).expect("create file");
    file.write_all(&[0x00, 0x01, 0x02, 0x03, 0x04, 0x05])
        .expect("write garbage");
    drop(file);

    let file = std::fs::File::open(&path).expect("open broken file");
    match Decoder::try_from(file) {
        Ok(_) => panic!("garbage must not decode"),
        Err(error) => assert!(matches!(
            error,
            rodio::decoder::DecoderError::UnrecognizedFormat
        )),
    }
}

#[test]
fn the_loading_state_is_reported_before_playback_starts() {
    use std::sync::{Arc, Mutex};

    let fake = FakeOutput::new();
    let for_factory = fake.clone();
    let factory = Box::new(move || -> Result<Box<dyn AudioOutput>, PlaybackError> {
        Ok(Box::new(for_factory.clone()))
    });

    let seen: Arc<Mutex<Vec<PlaybackStatus>>> = Arc::new(Mutex::new(Vec::new()));
    let recorder = Arc::clone(&seen);

    let mut session = PlaybackSession::new(factory, None);
    session.set_observer(Box::new(move |snapshot| {
        recorder.lock().expect("status log").push(snapshot.status);
    }));

    play(&mut session, 1, 0);

    let statuses = seen.lock().expect("status log").clone();
    let loading = statuses
        .iter()
        .position(|status| *status == PlaybackStatus::Loading)
        .expect("a loading snapshot is emitted");
    let playing = statuses
        .iter()
        .position(|status| *status == PlaybackStatus::Playing)
        .expect("a playing snapshot is emitted");
    assert!(loading < playing, "loading must come first: {statuses:?}");
}

#[test]
fn enqueueing_into_an_empty_queue_selects_the_first_entry() {
    let (mut session, _fake) = session();

    let snapshot = session
        .request(PlaybackRequest::Enqueue {
            tracks: test_tracks(2),
        })
        .expect("enqueue");

    assert_eq!(snapshot.status, PlaybackStatus::Idle);
    assert_eq!(snapshot.queue_index, Some(0));
    assert_eq!(
        snapshot.track.as_ref().map(|track| track.track_id.as_str()),
        Some("track-0")
    );
}

/// A snapshot built the way the engine builds one, for the contract tests below.
fn playing_snapshot_with_artwork() -> PlaybackSnapshot {
    let entry = super::QueueEntry {
        track_id: "t1".to_string(),
        title: "Midnight Drive".to_string(),
        artist_name: Some("Night Runner".to_string()),
        album_title: Some("Neon".to_string()),
        duration_ms: Some(215_000),
        has_artwork: true,
        artwork_mime: Some("image/png".to_string()),
    };
    PlaybackSnapshot {
        revision: 7,
        status: PlaybackStatus::Playing,
        track: Some(entry.clone()),
        position_ms: 4_250,
        duration_ms: Some(215_000),
        volume: 1.0,
        muted: false,
        volume_source: VolumeSource::System,
        queue: vec![entry],
        queue_index: Some(0),
        error: None,
    }
}

/// The UI validates every snapshot with `src/playback/parse.ts` before it is
/// allowed to repaint the player. A field renamed or dropped on this side makes
/// that validation fail, and a failed snapshot leaves the player frozen on the
/// previous state even though audio is playing. Pinning both sides to one file
/// makes that drift a test failure instead of a silent freeze.
#[test]
fn the_snapshot_serialises_to_the_fixture_the_ui_parses() {
    let actual = serde_json::to_value(playing_snapshot_with_artwork()).expect("serialise");
    let expected: serde_json::Value = serde_json::from_str(include_str!(
        "../../../src/playback/__fixtures__/playback-snapshot.json"
    ))
    .expect("the fixture is valid JSON");

    assert_eq!(actual, expected);
}

fn sorted_keys(value: &serde_json::Value) -> Vec<String> {
    let mut keys: Vec<String> = value
        .as_object()
        .expect("a JSON object")
        .keys()
        .cloned()
        .collect();
    keys.sort();
    keys
}

/// The contract test above builds a snapshot by hand. This one starts playback on
/// the real session, so a field that `entry()` forgets to fill cannot pass.
#[test]
fn a_snapshot_from_the_real_playback_path_matches_the_ui_contract() {
    let (mut session, _output) = session();
    session
        .request(PlaybackRequest::PlayQueue {
            tracks: test_tracks(2),
            start_index: 0,
        })
        .expect("queue starts");
    let snapshot = session
        .request(PlaybackRequest::Snapshot)
        .expect("snapshot");

    let actual = serde_json::to_value(&snapshot).expect("serialise");
    let expected: serde_json::Value = serde_json::from_str(include_str!(
        "../../../src/playback/__fixtures__/playback-snapshot.json"
    ))
    .expect("the fixture is valid JSON");

    assert_eq!(sorted_keys(&actual), sorted_keys(&expected));
    assert_eq!(
        sorted_keys(&actual["track"]),
        sorted_keys(&expected["track"])
    );
    assert_eq!(
        sorted_keys(&actual["queue"][0]),
        sorted_keys(&expected["queue"][0])
    );
}

#[test]
fn a_queue_entry_carries_the_artwork_metadata_of_its_track() {
    let mut track = test_tracks(1).remove(0);
    track.has_artwork = true;
    track.artwork_mime = Some("image/png".to_string());

    let entry = track.entry(None);

    assert!(
        entry.has_artwork,
        "the player would show a placeholder instead of the cover"
    );
    assert_eq!(entry.artwork_mime.as_deref(), Some("image/png"));
}
