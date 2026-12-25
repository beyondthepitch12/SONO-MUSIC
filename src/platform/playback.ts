import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

import { parseIpcError, SonoError } from '@/core/errors';
import type { TrackId } from '@/core/ids';
import { err, ok, type Result } from '@/core/result';
import { parsePlaybackState } from '@/playback/parse';
import type { PlaybackService, PlaybackState } from '@/playback';

import { requireDesktop } from './runtime';

/**
 * Desktop implementation of the playback contract.
 *
 * Commands carry user intent; the worker answers with the resulting state, and
 * `sono://playback-state` events push later changes (position ticks, end of
 * track, device loss). Both paths are validated before the UI sees them.
 */

/** Event emitted by the Rust audio worker whenever playback state changes. */
export const PLAYBACK_STATE_EVENT = 'sono://playback-state';

async function run(
  action: string,
  operation: () => Promise<unknown>,
): Promise<Result<PlaybackState, SonoError>> {
  try {
    requireDesktop(action);
    return ok(parsePlaybackState(await operation()));
  } catch (cause) {
    return err(parseIpcError(cause));
  }
}

function getState(): Promise<Result<PlaybackState, SonoError>> {
  return run('read playback state', () => invoke<unknown>('playback_state'));
}

function playTrack(trackId: TrackId): Promise<Result<PlaybackState, SonoError>> {
  return run('play a track', () => invoke<unknown>('playback_play_track', { trackId }));
}

function playTracks(
  trackIds: readonly TrackId[],
  startIndex: number,
): Promise<Result<PlaybackState, SonoError>> {
  return run('play tracks', () =>
    invoke<unknown>('playback_play_tracks', { trackIds: [...trackIds], startIndex }),
  );
}

function playQueueIndex(index: number): Promise<Result<PlaybackState, SonoError>> {
  return run('play a queue entry', () => invoke<unknown>('playback_play_queue_index', { index }));
}

function enqueue(trackIds: readonly TrackId[]): Promise<Result<PlaybackState, SonoError>> {
  return run('add tracks to the queue', () =>
    invoke<unknown>('playback_enqueue', { trackIds: [...trackIds] }),
  );
}

function removeFromQueue(index: number): Promise<Result<PlaybackState, SonoError>> {
  return run('remove a queue entry', () =>
    invoke<unknown>('playback_remove_from_queue', { index }),
  );
}

function clearQueue(): Promise<Result<PlaybackState, SonoError>> {
  return run('clear the queue', () => invoke<unknown>('playback_clear_queue'));
}

function next(): Promise<Result<PlaybackState, SonoError>> {
  return run('skip to the next track', () => invoke<unknown>('playback_next'));
}

function previous(): Promise<Result<PlaybackState, SonoError>> {
  return run('go back', () => invoke<unknown>('playback_previous'));
}

function pause(): Promise<Result<PlaybackState, SonoError>> {
  return run('pause playback', () => invoke<unknown>('playback_pause'));
}

function resume(): Promise<Result<PlaybackState, SonoError>> {
  return run('resume playback', () => invoke<unknown>('playback_resume'));
}

function stop(): Promise<Result<PlaybackState, SonoError>> {
  return run('stop playback', () => invoke<unknown>('playback_stop'));
}

function seek(positionMs: number): Promise<Result<PlaybackState, SonoError>> {
  return run('seek', () => invoke<unknown>('playback_seek', { positionMs: Math.max(0, positionMs) }));
}

function setVolume(volume: number): Promise<Result<PlaybackState, SonoError>> {
  return run('change the volume', () => invoke<unknown>('playback_set_volume', { volume }));
}

function setMuted(muted: boolean): Promise<Result<PlaybackState, SonoError>> {
  return run('mute playback', () => invoke<unknown>('playback_set_muted', { muted }));
}

async function supportedFormats(): Promise<Result<readonly string[], SonoError>> {
  try {
    requireDesktop('read the playable formats');
    const payload = await invoke<unknown>('playback_supported_formats');
    if (!Array.isArray(payload) || payload.some((entry) => typeof entry !== 'string')) {
      throw new SonoError(
        'platform-unavailable',
        'The SONO backend returned an unexpected format list.',
      );
    }
    return ok(payload as string[]);
  } catch (cause) {
    return err(parseIpcError(cause));
  }
}

/** Subscribes to playback events; returns an unsubscribe function. */
function onState(listener: (state: PlaybackState) => void): () => void {
  try {
    requireDesktop('follow playback');
  } catch {
    return () => {};
  }

  let disposed = false;
  let unlisten: (() => void) | null = null;

  void listen<unknown>(PLAYBACK_STATE_EVENT, (event) => {
    try {
      listener(parsePlaybackState(event.payload));
    } catch (cause) {
      // A malformed event must not break a player that already works, but staying
      // quiet about it hides a frozen player, which is what a contract mismatch
      // looks like from the outside.
      console.warn('SONO ignored an invalid playback state event', cause);
    }
  })
    .then((stopListening) => {
      if (disposed) {
        stopListening();
        return;
      }
      unlisten = stopListening;
    })
    .catch(() => {
      // Without the event bridge, command replies still update the player.
    });

  return () => {
    disposed = true;
    unlisten?.();
  };
}

export const desktopPlayback: PlaybackService = {
  clearQueue,
  enqueue,
  getState,
  next,
  pause,
  playQueueIndex,
  playTrack,
  playTracks,
  previous,
  removeFromQueue,
  resume,
  seek,
  setMuted,
  setVolume,
  stop,
  subscribe: onState,
  supportedFormats,
};
