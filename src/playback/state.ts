/**
 * Reducer for the playback view.
 *
 * Backend snapshots arrive from two places (command replies and state events) and
 * may be out of order, so every one carries a revision. Anything older than what
 * the UI already shows is dropped: a late position tick from the previous track
 * must never repaint the player with the old track.
 */

import type { SonoError } from '@/core/errors';
import type { PlaybackState } from '@/playback';
import { INITIAL_PLAYBACK_STATE } from '@/playback';

export interface PlaybackView {
  readonly playback: PlaybackState;
  /** Last command failure, for the message the user sees. */
  readonly actionError: SonoError | null;
  /** True while a command is in flight. */
  readonly pending: boolean;
  /** True when the desktop shell is missing (browser preview). */
  readonly unavailable: boolean;
}

export const INITIAL_PLAYBACK_VIEW: PlaybackView = {
  playback: INITIAL_PLAYBACK_STATE,
  actionError: null,
  pending: false,
  unavailable: false,
};

/**
 * Applies a snapshot. Returns the same object when the snapshot is stale, so
 * React sees no change and does not re-render.
 */
export function applySnapshot(view: PlaybackView, next: PlaybackState): PlaybackView {
  if (next.revision < view.playback.revision) {
    return view;
  }
  if (next.revision === view.playback.revision && view.playback.status === next.status) {
    // Same revision with the same status is the same state; a duplicate event
    // must not force a re-render.
    return view;
  }
  return { ...view, playback: next };
}

export function withPending(view: PlaybackView, pending: boolean): PlaybackView {
  return view.pending === pending ? view : { ...view, pending };
}

export function withActionError(view: PlaybackView, error: SonoError | null): PlaybackView {
  if (view.actionError === error) {
    return view;
  }
  return { ...view, actionError: error, unavailable: error?.code === 'platform-unavailable' };
}
