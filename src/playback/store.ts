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
  void run((service) => service.getState());
}

async function run(
  operation: (service: PlaybackService) => Promise<Result<PlaybackState, SonoError>>,
): Promise<void> {
  setView(withPending(view, true));
  const result = await operation(desktopPlayback);
  if (result.ok) {
    const next = withPending(withActionError(applySnapshot(view, result.value), null), false);
    setView(next);
    return;
  }
  setView(withPending(withActionError(view, result.error), false));
}

export const playbackActions = {
  playTrack: (trackId: TrackId): Promise<void> => run((service) => service.playTrack(trackId)),
  playTracks: (trackIds: readonly TrackId[], startIndex: number): Promise<void> =>
    run((service) => service.playTracks(trackIds, startIndex)),
  playQueueIndex: (index: number): Promise<void> => run((service) => service.playQueueIndex(index)),
  enqueue: (trackIds: readonly TrackId[]): Promise<void> => run((service) => service.enqueue(trackIds)),
  removeFromQueue: (index: number): Promise<void> => run((service) => service.removeFromQueue(index)),
  clearQueue: (): Promise<void> => run((service) => service.clearQueue()),
  next: (): Promise<void> => run((service) => service.next()),
  previous: (): Promise<void> => run((service) => service.previous()),
  stop: (): Promise<void> => run((service) => service.stop()),
  seek: (positionMs: number): Promise<void> => run((service) => service.seek(positionMs)),
  setVolume: (volume: number): Promise<void> => run((service) => service.setVolume(volume)),
  setMuted: (muted: boolean): Promise<void> => run((service) => service.setMuted(muted)),
  /** Pause when playing, resume otherwise. The backend decides, not the UI. */
  toggle: (): Promise<void> =>
    run((service) => (view.playback.status === 'playing' ? service.pause() : service.resume())),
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
