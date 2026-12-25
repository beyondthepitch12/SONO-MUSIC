//! The audio worker.
//!
//! One thread owns the output device, the queue, and the state machine for the
//! whole app lifetime. Commands arrive on a channel and are applied in order; the
//! worker answers each one with the resulting snapshot. Between commands it wakes
//! four times a second to sample the playback position and to notice the end of a
//! track, and emits `sono://playback-state` only when something actually changed.
//!
//! Nothing here touches SQLite: tracks arrive already resolved, so a slow disk or
//! a long import can never stall audio, and audio can never hold a database lock.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use tauri::{AppHandle, Emitter};

use super::output::{AudioOutput, RodioOutput};
use super::session::PlaybackSession;
use super::volume::platform_factory;
use super::{codes, PlaybackError, PlaybackRequest, PlaybackSnapshot};

/// Event carrying `PlaybackSnapshot` payloads to the UI.
pub const PLAYBACK_STATE_EVENT: &str = "sono://playback-state";

/// How often the worker samples the audio clock. 250 ms is smooth enough for a
/// progress bar and costs four wake-ups per second, not a busy loop.
const TICK: Duration = Duration::from_millis(250);

struct EngineCommand {
    request: PlaybackRequest,
    reply: Option<Sender<Result<PlaybackSnapshot, PlaybackError>>>,
}

/// Cheap, cloneable handle used by the Tauri commands.
#[derive(Clone)]
pub struct PlaybackHandle {
    sender: Sender<EngineCommand>,
}

impl PlaybackHandle {
    /// Sends a request and waits for the worker's answer. Blocking: callers must
    /// be off the UI thread (the commands use `spawn_blocking`).
    pub fn request(&self, request: PlaybackRequest) -> Result<PlaybackSnapshot, PlaybackError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.sender
            .send(EngineCommand {
                request,
                reply: Some(reply_tx),
            })
            .map_err(|_| {
                PlaybackError::new(
                    codes::ENGINE_UNAVAILABLE,
                    "The audio engine is not running.",
                )
            })?;

        reply_rx.recv().map_err(|_| {
            PlaybackError::new(
                codes::ENGINE_UNAVAILABLE,
                "The audio engine stopped before answering.",
            )
        })?
    }

    pub fn snapshot(&self) -> Result<PlaybackSnapshot, PlaybackError> {
        self.request(PlaybackRequest::Snapshot)
    }

    /// Asks the worker to release the device and exit.
    pub fn shutdown(&self) {
        let _ = self.sender.send(EngineCommand {
            request: PlaybackRequest::Shutdown,
            reply: None,
        });
    }
}

/// Owns the worker thread. Dropping it stops the audio and joins the thread.
pub struct PlaybackEngine {
    handle: PlaybackHandle,
    worker: Option<JoinHandle<()>>,
}

impl PlaybackEngine {
    pub fn start(app: AppHandle) -> Self {
        let (sender, receiver) = mpsc::channel();
        let handle = PlaybackHandle { sender };

        let spawned = thread::Builder::new()
            .name("sono-audio".to_string())
            .spawn(move || run_worker(app, receiver));

        match spawned {
            Ok(worker) => Self {
                handle,
                worker: Some(worker),
            },
            Err(error) => {
                // The receiver was dropped with the closure, so every request now
                // fails with `engine-unavailable` instead of hanging.
                eprintln!("[sono] the audio worker could not start: {error}");
                Self {
                    handle,
                    worker: None,
                }
            }
        }
    }

    pub fn handle(&self) -> &PlaybackHandle {
        &self.handle
    }
}

impl Drop for PlaybackEngine {
    fn drop(&mut self) {
        self.handle.shutdown();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn run_worker(app: AppHandle, receiver: Receiver<EngineCommand>) {
    let factory =
        Box::new(|| RodioOutput::open().map(|output| Box::new(output) as Box<dyn AudioOutput>));
    // The platform control is created here, on the thread that owns the audio
    // device, because COM belongs to a thread. When it cannot be created the
    // session keeps its own gain and reports `internal` as the volume source.
    let mut session = PlaybackSession::new(factory, Some(platform_factory()));

    // Every state change, including the transient `loading`, reaches the UI as an
    // event. The command reply carries the same snapshot, so a missed event is
    // never the difference between a working and a broken player.
    let events = app.clone();
    session.set_observer(Box::new(move |snapshot| emit(&events, snapshot)));

    loop {
        match receiver.recv_timeout(TICK) {
            Ok(command) => {
                let shutting_down = matches!(command.request, PlaybackRequest::Shutdown);
                let result = session.request(command.request);
                if let Some(reply) = command.reply {
                    let _ = reply.send(result);
                }
                if shutting_down {
                    break;
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                let _ = session.tick();
            }
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}

fn emit(app: &AppHandle, snapshot: &PlaybackSnapshot) {
    if let Err(error) = app.emit(PLAYBACK_STATE_EVENT, snapshot) {
        eprintln!("[sono] could not emit playback state: {error}");
    }
}
