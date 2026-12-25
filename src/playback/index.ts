/**
 * Playback contract.
 *
 * Mirrors `src-tauri/src/playback/mod.rs`. The Rust audio worker owns the device,
 * the queue, and the position clock; the UI renders what the backend reports and
 * never advances a timer of its own. A state that says `playing` therefore means
 * the engine started the source, not that a component decided to look busy.
 */

import type { SonoError } from '@/core/errors';
import type { TrackId } from '@/core/ids';
import type { Result } from '@/core/result';

export type PlaybackStatus = 'idle' | 'loading' | 'playing' | 'paused' | 'ended' | 'error';

/**
 * Where the volume comes from. `system` means SONO drives the Windows master
 * volume and mute, so the player bar controls the whole machine; `internal` is the
 * fallback where SONO applies its own gain because the platform offered no control.
 */
export type VolumeSource = 'system' | 'internal';

/** One queue row, as reported by the backend. */
export interface QueueEntry {
  readonly trackId: TrackId;
  readonly title: string;
  readonly artistName: string | null;
  readonly albumTitle: string | null;
  readonly durationMs: number | null;
  readonly hasArtwork: boolean;
  readonly artworkMime: string | null;
}

export interface PlaybackFailure {
  readonly code: string;
  readonly message: string;
}

export interface PlaybackState {
  /** Strictly increasing. Older payloads must never overwrite a newer track. */
  readonly revision: number;
  readonly status: PlaybackStatus;
  readonly track: QueueEntry | null;
  readonly positionMs: number;
  readonly durationMs: number | null;
  readonly volume: number;
  readonly muted: boolean;
  readonly volumeSource: VolumeSource;
  readonly queue: readonly QueueEntry[];
  readonly queueIndex: number | null;
  readonly error: PlaybackFailure | null;
}

export const INITIAL_PLAYBACK_STATE: PlaybackState = {
  revision: 0,
  status: 'idle',
  track: null,
  positionMs: 0,
  durationMs: null,
  volume: 1,
  muted: false,
  volumeSource: 'internal',
  queue: [],
  queueIndex: null,
  error: null,
};

export interface PlaybackService {
  getState(): Promise<Result<PlaybackState, SonoError>>;
  playTrack(trackId: TrackId): Promise<Result<PlaybackState, SonoError>>;
  /** Replaces the queue with `trackIds` and starts at `startIndex`. */
  playTracks(trackIds: readonly TrackId[], startIndex: number): Promise<Result<PlaybackState, SonoError>>;
  playQueueIndex(index: number): Promise<Result<PlaybackState, SonoError>>;
  enqueue(trackIds: readonly TrackId[]): Promise<Result<PlaybackState, SonoError>>;
  removeFromQueue(index: number): Promise<Result<PlaybackState, SonoError>>;
  clearQueue(): Promise<Result<PlaybackState, SonoError>>;
  next(): Promise<Result<PlaybackState, SonoError>>;
  previous(): Promise<Result<PlaybackState, SonoError>>;
  pause(): Promise<Result<PlaybackState, SonoError>>;
  resume(): Promise<Result<PlaybackState, SonoError>>;
  stop(): Promise<Result<PlaybackState, SonoError>>;
  seek(positionMs: number): Promise<Result<PlaybackState, SonoError>>;
  setVolume(volume: number): Promise<Result<PlaybackState, SonoError>>;
  setMuted(muted: boolean): Promise<Result<PlaybackState, SonoError>>;
  supportedFormats(): Promise<Result<readonly string[], SonoError>>;
  /** Subscribes to backend state events; returns an unsubscribe function. */
  subscribe(listener: (state: PlaybackState) => void): () => void;
}

/** True when the backend has a track loaded, playing or paused. */
export function isLoaded(state: PlaybackState): boolean {
  return state.track !== null && (state.status === 'playing' || state.status === 'paused');
}

/** True when a seek or transport control can act on something. */
export function canControl(state: PlaybackState): boolean {
  return state.track !== null && state.status !== 'loading';
}

export function hasNext(state: PlaybackState): boolean {
  return state.queueIndex !== null && state.queueIndex < state.queue.length - 1;
}

export function hasPrevious(state: PlaybackState): boolean {
  return state.queueIndex !== null && state.queueIndex > 0;
}
