/**
 * Playback contract.
 *
 * Contract only: SONO has no audio engine yet, so the shell renders the honest
 * idle state below. When the playback milestone lands, a real engine implements
 * `PlaybackService` and the UI will not need to change.
 */

import type { TrackId } from '@/core/ids';

export type PlaybackStatus = 'idle' | 'loading' | 'playing' | 'paused' | 'ended' | 'error';

export type RepeatMode = 'off' | 'one' | 'all';

export interface PlaybackState {
  readonly status: PlaybackStatus;
  /** `null` means nothing is loaded. Never point at a track that cannot play. */
  readonly trackId: TrackId | null;
  readonly positionMs: number;
  readonly durationMs: number | null;
  readonly volume: number;
  readonly muted: boolean;
  readonly repeat: RepeatMode;
  readonly shuffle: boolean;
  readonly errorMessage: string | null;
}

export const INITIAL_PLAYBACK_STATE: PlaybackState = {
  status: 'idle',
  trackId: null,
  positionMs: 0,
  durationMs: null,
  volume: 1,
  muted: false,
  repeat: 'off',
  shuffle: false,
  errorMessage: null,
};

export type PlaybackListener = (state: PlaybackState) => void;

export interface PlaybackService {
  getState(): PlaybackState;
  /** Loads a playable local track and prepares the audio pipeline. */
  load(trackId: TrackId): Promise<void>;
  play(): Promise<void>;
  pause(): Promise<void>;
  stop(): Promise<void>;
  seek(positionMs: number): Promise<void>;
  setVolume(volume: number): Promise<void>;
  setMuted(muted: boolean): Promise<void>;
  setRepeat(mode: RepeatMode): Promise<void>;
  setShuffle(enabled: boolean): Promise<void>;
  subscribe(listener: PlaybackListener): () => void;
}
