import { describe, expect, it } from 'vitest';

import { SonoError } from '@/core/errors';
import { parsePlaybackState, parseQueueEntry } from '@/playback/parse';

const entry = {
  trackId: 'track-1',
  title: 'Midnight Drive',
  artistName: 'Night Runner',
  albumTitle: 'Neon',
  durationMs: 215_000,
  hasArtwork: true,
  artworkMime: 'image/png',
};

const state = {
  revision: 7,
  status: 'playing',
  track: entry,
  positionMs: 42_000,
  durationMs: 215_000,
  volume: 0.8,
  muted: false,
  queue: [entry],
  queueIndex: 0,
  error: null,
};

describe('parsePlaybackState', () => {
  it('accepts a complete payload from the audio worker', () => {
    const parsed = parsePlaybackState(state);
    expect(parsed.revision).toBe(7);
    expect(parsed.status).toBe('playing');
    expect(parsed.track?.title).toBe('Midnight Drive');
    expect(parsed.queue).toHaveLength(1);
    expect(parsed.queueIndex).toBe(0);
    expect(parsed.error).toBeNull();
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
    expect(parsed.trackId).toBe('track-1');
    expect(parsed.artistName).toBeNull();
    expect(parsed.durationMs).toBeNull();
    expect(parsed.hasArtwork).toBe(false);
  });

  it('rejects an entry without a title', () => {
    expect(() => parseQueueEntry({ ...entry, title: 42 })).toThrow(/"title" must be a string/);
  });
});
