import { describe, expect, it } from 'vitest';

import { SonoError } from '@/core/errors';
import type { PlaybackState } from '@/playback';
import { parsePlaybackState } from '@/playback/parse';

import enginePayload from '@/playback/__fixtures__/playback-snapshot.json';
import {
  applySnapshot,
  INITIAL_PLAYBACK_VIEW,
  withActionError,
  withPending,
} from '@/playback/state';

function snapshot(revision: number, status: PlaybackState['status'] = 'playing'): PlaybackState {
  return {
    revision,
    status,
    track: null,
    positionMs: revision * 100,
    durationMs: 1000,
    volume: 1,
    muted: false,
    volumeSource: 'system',
    queue: [],
    queueIndex: null,
    error: null,
  };
}

describe('applySnapshot', () => {
  it('applies a newer revision', () => {
    const view = applySnapshot(INITIAL_PLAYBACK_VIEW, snapshot(2));
    expect(view.playback.revision).toBe(2);
    expect(view.playback.positionMs).toBe(200);
  });

  it('drops a stale revision so an old track cannot repaint the player', () => {
    const current = applySnapshot(INITIAL_PLAYBACK_VIEW, snapshot(5));
    const stale = applySnapshot(current, snapshot(4, 'paused'));
    expect(stale).toBe(current);
    expect(stale.playback.status).toBe('playing');
  });

  it('ignores a duplicate of the state it already shows', () => {
    const current = applySnapshot(INITIAL_PLAYBACK_VIEW, snapshot(3));
    expect(applySnapshot(current, snapshot(3))).toBe(current);
  });

  it('applies a same-revision status change', () => {
    const current = applySnapshot(INITIAL_PLAYBACK_VIEW, snapshot(3));
    const next = applySnapshot(current, snapshot(3, 'paused'));
    expect(next.playback.status).toBe('paused');
  });
});

describe('view helpers', () => {
  it('tracks the pending flag without needless copies', () => {
    const pending = withPending(INITIAL_PLAYBACK_VIEW, true);
    expect(pending.pending).toBe(true);
    expect(withPending(pending, true)).toBe(pending);
    expect(withPending(pending, false).pending).toBe(false);
  });

  it('marks the browser preview as unavailable', () => {
    const error = new SonoError('platform-unavailable', 'Launch the desktop shell.');
    const view = withActionError(INITIAL_PLAYBACK_VIEW, error);
    expect(view.unavailable).toBe(true);
    expect(view.actionError).toBe(error);
    expect(withActionError(view, null).unavailable).toBe(false);
  });

  it('keeps an engine error from marking the shell unavailable', () => {
    const view = withActionError(
      INITIAL_PLAYBACK_VIEW,
      new SonoError('unsupported-format', 'SONO cannot decode OPUS files yet.'),
    );
    expect(view.unavailable).toBe(false);
  });
});

describe('player synchronisation with the engine', () => {
  it('moves the player from idle to the track the engine is playing', () => {
    const parsed = parsePlaybackState(enginePayload);

    const view = applySnapshot(INITIAL_PLAYBACK_VIEW, parsed);

    expect(view.playback.status).toBe('playing');
    expect(view.playback.track?.title).toBe('Midnight Drive');
    expect(view.playback.track?.hasArtwork).toBe(true);
    expect(view.playback.positionMs).toBe(4_250);
    expect(view.playback.durationMs).toBe(215_000);
    expect(view.playback.queueIndex).toBe(0);
  });

  it('follows a position tick from the engine without touching the track', () => {
    const playing = applySnapshot(INITIAL_PLAYBACK_VIEW, parsePlaybackState(enginePayload));
    const tick = parsePlaybackState({
      ...enginePayload,
      revision: 8,
      positionMs: 5_000,
    });

    const view = applySnapshot(playing, tick);

    expect(view.playback.positionMs).toBe(5_000);
    expect(view.playback.track?.trackId).toBe(playing.playback.track?.trackId);
    expect(view.playback.status).toBe('playing');
  });

  it('ignores a late tick from the previous revision', () => {
    const playing = applySnapshot(INITIAL_PLAYBACK_VIEW, parsePlaybackState(enginePayload));
    const late = parsePlaybackState({ ...enginePayload, revision: 6, positionMs: 900 });

    expect(applySnapshot(playing, late)).toBe(playing);
  });
});
