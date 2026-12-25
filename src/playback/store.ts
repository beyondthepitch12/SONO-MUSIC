/**
 * Playback state shared by the whole UI.
 *
 * One module-level store subscribes to the backend once, so the player bar, the
 * now-playing panel, and the track lists all read the same snapshot. Actions call
 * the `PlaybackService`; the reply and any later event both flow through the
 * revision guard in `state.ts`, which keeps an out-of-order event from repainting
 * the player with the previous track.
 */

import { useEffect, useSyncExternalStore } from 'react';

import type { SonoError } from '@/core/errors';
import type { TrackId } from '@/core/ids';
import type { Result } from '@/core/result';
import { desktopPlayback } from '@/platform';
import type { PlaybackService, PlaybackState } from '@/playback';
import {
  applySnapshot,
  INITIAL_PLAYBACK_VIEW,
  withActionError,
  withPending,
  type PlaybackView,
} from '@/playback/state';

let view: PlaybackView = INITIAL_PLAYBACK_VIEW;
const listeners = new Set<() => void>();
let started = false;

function setView(next: PlaybackView): void {
  if (next === view) {
    return;
  }
  view = next;
  for (const listener of listeners) {
    listener();
  }
}

function getSnapshot(): PlaybackView {
  return view;
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  start();
  return () => {
    listeners.delete(listener);
  };
}

/** Applies a backend snapshot; stale revisions are ignored. */
export function applyPlaybackState(state: PlaybackState): void {
  setView(applySnapshot(view, state));
}

function start(): void {
  if (started) {
    return;
  }
  started = true;
  desktopPlayback.subscribe(applyPlaybackState);
  void run('state', (service) => service.getState());
}

/**
 * The command whose answer is still outstanding, by the key of the request.
 *
 * Controls stay enabled while a command runs, so a held or double-clicked button
 * would otherwise send the same request twice: two `playTrack` calls restart the
 * track that had just started. Repeating the identical request is dropped;
 * different requests still go out, because the worker applies them in order.
 */
let inFlight: string | null = null;

interface RunOptions {
  /**
   * A continuous adjustment, not a request the user waits for. It must not raise
   * the bar's `Working…` flag: a drag sends these many times a second.
   */
  readonly quiet?: boolean;
}

async function run(
  key: string,
  operation: (service: PlaybackService) => Promise<Result<PlaybackState, SonoError>>,
  options: RunOptions = {},
): Promise<void> {
  if (inFlight === key) {
    return;
  }
  inFlight = key;
  if (!options.quiet) {
    setView(withPending(view, true));
  }
  try {
    const result = await operation(desktopPlayback);
    const next = result.ok
      ? withActionError(applySnapshot(view, result.value), null)
      : withActionError(view, result.error);
    setView(options.quiet ? next : withPending(next, false));
  } finally {
    inFlight = null;
    // A service that rejects instead of returning an error must not leave the
    // bar saying "Working…" forever.
    if (!options.quiet) {
      setView(withPending(view, false));
    }
  }
}

export const playbackActions = {
  playTrack: (trackId: TrackId): Promise<void> =>
    run(`play:${trackId}`, (service) => service.playTrack(trackId)),
  playTracks: (trackIds: readonly TrackId[], startIndex: number): Promise<void> =>
    run(`play-many:${startIndex}`, (service) => service.playTracks(trackIds, startIndex)),
  playQueueIndex: (index: number): Promise<void> =>
    run(`queue-play:${index}`, (service) => service.playQueueIndex(index)),
  enqueue: (trackIds: readonly TrackId[]): Promise<void> =>
    run('enqueue', (service) => service.enqueue(trackIds)),
  removeFromQueue: (index: number): Promise<void> =>
    run(`dequeue:${index}`, (service) => service.removeFromQueue(index)),
  clearQueue: (): Promise<void> => run('clear-queue', (service) => service.clearQueue()),
  next: (): Promise<void> => run('next', (service) => service.next()),
  previous: (): Promise<void> => run('previous', (service) => service.previous()),
  stop: (): Promise<void> => run('stop', (service) => service.stop()),
  seek: (positionMs: number): Promise<void> =>
    run(`seek:${positionMs}`, (service) => service.seek(positionMs)),
  setVolume: (volume: number): Promise<void> =>
    run(`volume:${volume}`, (service) => service.setVolume(volume), { quiet: true }),
  setMuted: (muted: boolean): Promise<void> =>
    run(`mute:${muted}`, (service) => service.setMuted(muted)),
  /** Pause when playing, resume otherwise. The backend decides, not the UI. */
  toggle: (): Promise<void> =>
    run('toggle', (service) =>
      view.playback.status === 'playing' ? service.pause() : service.resume(),
    ),
  dismissError: (): void => {
    setView(withActionError(view, null));
  },
};

export function usePlayback(): PlaybackView {
  const snapshot = useSyncExternalStore(subscribe, getSnapshot, getSnapshot);
  useEffect(() => {
    start();
  }, []);
  return snapshot;
}

let formats: readonly string[] | null = null;
const formatListeners = new Set<() => void>();

function subscribeFormats(listener: () => void): () => void {
  formatListeners.add(listener);
  void loadFormats();
  return () => {
    formatListeners.delete(listener);
  };
}

function getFormats(): readonly string[] | null {
  return formats;
}

async function loadFormats(): Promise<void> {
  if (formats !== null) {
    return;
  }
  const result = await desktopPlayback.supportedFormats();
  if (result.ok) {
    formats = result.value;
  } else if (result.error.code === 'platform-unavailable') {
    // Browser preview: no engine, so nothing is playable and the screens already
    // say that playback needs the desktop shell.
    formats = [];
  } else {
    return;
  }
  for (const listener of formatListeners) {
    listener();
  }
}

/** Formats the engine can decode, or `[]` until the backend answers. */
export function useSupportedPlaybackFormats(): readonly string[] {
  const value = useSyncExternalStore(subscribeFormats, getFormats, getFormats);
  useEffect(() => {
    void loadFormats();
  }, []);
  return value ?? [];
}
