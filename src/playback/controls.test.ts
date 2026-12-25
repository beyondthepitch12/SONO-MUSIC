import { describe, expect, it } from 'vitest';

import { asTrackId } from '@/core/ids';
import { INITIAL_PLAYBACK_STATE, type PlaybackState } from '@/playback';
import {
  controlAvailability,
  displayedVolume,
  muteLabel,
  needsUnmute,
  volumeLabel,
} from '@/playback/controls';

const TRACK = {
  trackId: asTrackId('track-1'),
  title: 'Midnight Drive',
  artistName: 'Night Runner',
  albumTitle: 'Neon',
  format: 'FLAC',
  durationMs: 215_000,
  hasArtwork: false,
  artworkMime: null,
};

function state(overrides: Partial<PlaybackState> = {}): PlaybackState {
  return { ...INITIAL_PLAYBACK_STATE, ...overrides };
}

const loaded = state({
  status: 'playing',
  track: TRACK,
  durationMs: 215_000,
  queue: [TRACK],
  queueIndex: 0,
});

describe('controlAvailability', () => {
  it('offers the transport once a track is selected', () => {
    expect(controlAvailability(loaded, false).transport).toBe(true);
    expect(controlAvailability(loaded, false).seek).toBe(true);
  });

  it('has no in-flight input, so a command cannot disable the controls', () => {
    // The signature is the guarantee: nothing about a pending request can reach
    // this decision, so the pointer never turns into the not-allowed cursor for
    // the length of a round-trip.
    expect(Object.keys(controlAvailability(loaded, false)).sort()).toEqual([
      'seek',
      'transport',
      'volume',
    ]);
  });

  it('keeps the volume available before a track is chosen', () => {
    const idle = controlAvailability(state(), false);
    expect(idle.transport).toBe(false);
    expect(idle.seek).toBe(false);
    expect(idle.volume).toBe(true);
  });

  it('offers nothing when the desktop engine is missing', () => {
    expect(controlAvailability(loaded, true)).toEqual({
      transport: false,
      seek: false,
      volume: false,
    });
  });

  it('disables seeking while the duration is unknown', () => {
    const unknown = state({ status: 'playing', track: TRACK, durationMs: null });
    expect(controlAvailability(unknown, false).seek).toBe(false);
  });

  it('disables the transport while a track is still loading', () => {
    const loading = state({ status: 'loading', track: TRACK, durationMs: 215_000 });
    expect(controlAvailability(loading, false).transport).toBe(false);
  });
});

describe('displayedVolume', () => {
  it('shows the backend volume when nothing is being dragged', () => {
    expect(displayedVolume(0.4, false, null)).toBe(0.4);
  });

  it('shows zero while muted', () => {
    expect(displayedVolume(0.4, true, null)).toBe(0);
  });

  it('follows the pointer while dragging', () => {
    expect(displayedVolume(0.4, false, 0.7)).toBe(0.7);
  });

  it('keeps a dragged volume visible while muted', () => {
    // Otherwise the thumb jumps back to zero on every pointer move and the
    // control looks broken.
    expect(displayedVolume(0.4, true, 0.7)).toBe(0.7);
  });

  it('accepts a dragged volume of zero', () => {
    expect(displayedVolume(0.4, false, 0)).toBe(0);
  });
});

describe('volume labelling', () => {
  it('says the control moves the whole PC in system mode', () => {
    expect(volumeLabel('system')).toContain('whole PC');
    expect(muteLabel('system')).toContain('whole PC');
  });

  it('does not claim system reach in the fallback mode', () => {
    expect(volumeLabel('internal')).not.toContain('whole PC');
    expect(muteLabel('internal')).not.toContain('whole PC');
  });
});

describe('needsUnmute', () => {
  it('asks to unmute when a volume is chosen while muted', () => {
    expect(needsUnmute(0.5, true)).toBe(true);
  });

  it('leaves an unmuted player alone', () => {
    expect(needsUnmute(0.5, false)).toBe(false);
  });

  it('treats a dragged volume of zero as staying silent', () => {
    expect(needsUnmute(0, true)).toBe(false);
  });
});
