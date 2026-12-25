import { describe, expect, it } from 'vitest';

import { SonoError } from '@/core/errors';
import { parsePlaybackState, parseQueueEntry } from '@/playback/parse';

// The payload below is the one the Rust engine serialises, checked field for field
// by `the_snapshot_serialises_to_the_fixture_the_ui_parses` in
// `src-tauri/src/playback/tests.rs`. Both languages read this file, so neither side
// can change the shape without the other failing.
import enginePayload from '@/playback/__fixtures__/playback-snapshot.json';

const state = enginePayload as Record<string, unknown>;
const entry = enginePayload.track;

describe('parsePlaybackState', () => {
  it('accepts the payload the audio worker actually sends', () => {
    const parsed = parsePlaybackState(state);
    expect(parsed.revision).toBe(7);
    expect(parsed.status).toBe('playing');
    expect(parsed.track?.title).toBe('Midnight Drive');
    expect(parsed.queue).toHaveLength(1);
    expect(parsed.queueIndex).toBe(0);
    expect(parsed.error).toBeNull();
  });

  it('keeps the artwork metadata the player bar renders', () => {
    const parsed = parsePlaybackState(state);
    expect(parsed.track?.hasArtwork).toBe(true);
    expect(parsed.track?.artworkMime).toBe('image/png');
  });

  it('rejects a queue entry without artwork metadata instead of guessing', () => {
    // A backend that omits these fields used to freeze the player: every snapshot
    // failed validation and the UI kept showing the previous state.
    const { hasArtwork: _hasArtwork, ...withoutArtworkFlag } = entry;
    expect(() =>
      parsePlaybackState({ ...state, track: withoutArtworkFlag }),
    ).toThrow(/"hasArtwork" must be a boolean/);
  });

  it('accepts an idle payload with nothing loaded', () => {
    const parsed = parsePlaybackState({
      ...state,
      status: 'idle',
      track: null,
      durationMs: null,
      queue: [],
      queueIndex: null,
      positionMs: 0,
    });
    expect(parsed.track).toBeNull();
    expect(parsed.queueIndex).toBeNull();
    expect(parsed.durationMs).toBeNull();
  });

  it('keeps a backend playback failure', () => {
    const parsed = parsePlaybackState({
      ...state,
      status: 'error',
      error: { code: 'unsupported-format', message: 'SONO cannot decode OPUS files yet.' },
    });
    expect(parsed.error?.code).toBe('unsupported-format');
  });

  it('rejects an unknown status instead of guessing one', () => {
    expect(() => parsePlaybackState({ ...state, status: 'buffering' })).toThrow(SonoError);
  });

  it('rejects a queue index outside the queue', () => {
    expect(() => parsePlaybackState({ ...state, queueIndex: 4 })).toThrow(/outside the queue/);
  });

  it('rejects a payload without a queue', () => {
    const { queue: _queue, ...withoutQueue } = state;
    expect(() => parsePlaybackState(withoutQueue)).toThrow(/"queue" must be an array/);
  });

  it('rejects mistyped fields', () => {
    expect(() => parsePlaybackState({ ...state, volume: '0.8' })).toThrow(SonoError);
    expect(() => parsePlaybackState({ ...state, muted: 'no' })).toThrow(SonoError);
    expect(() => parsePlaybackState({ ...state, revision: Number.NaN })).toThrow(SonoError);
  });
});

describe('parseQueueEntry', () => {
  it('brands the track id and keeps null metadata', () => {
    const parsed = parseQueueEntry({
      ...entry,
      artistName: null,
      albumTitle: null,
      durationMs: null,
      artworkMime: null,
      hasArtwork: false,
    });
    expect(parsed.trackId).toBe('t1');
    expect(parsed.artistName).toBeNull();
    expect(parsed.durationMs).toBeNull();
    expect(parsed.hasArtwork).toBe(false);
  });

  it('rejects an entry without a title', () => {
    expect(() => parseQueueEntry({ ...entry, title: 42 })).toThrow(/"title" must be a string/);
  });
});
