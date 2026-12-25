import { describe, expect, it } from 'vitest';

import { resolvePlaybackShortcut, type ShortcutInput } from '@/playback/shortcuts';

function input(overrides: Partial<ShortcutInput>): ShortcutInput {
  return {
    key: '',
    ctrlKey: false,
    metaKey: false,
    altKey: false,
    shiftKey: false,
    isEditableTarget: false,
    ...overrides,
  };
}

const state = { volume: 0.5, muted: false };

describe('resolvePlaybackShortcut', () => {
  it('maps Space to play or pause', () => {
    expect(resolvePlaybackShortcut(input({ key: ' ' }), state)).toEqual({ kind: 'toggle' });
  });

  it('maps modified arrows to transport and volume', () => {
    expect(resolvePlaybackShortcut(input({ key: 'ArrowRight', ctrlKey: true }), state)).toEqual({
      kind: 'next',
    });
    expect(resolvePlaybackShortcut(input({ key: 'ArrowLeft', ctrlKey: true }), state)).toEqual({
      kind: 'previous',
    });
    expect(resolvePlaybackShortcut(input({ key: 'ArrowUp', ctrlKey: true }), state)).toEqual({
      kind: 'volume',
      volume: 0.55,
    });
    expect(resolvePlaybackShortcut(input({ key: 'ArrowDown', ctrlKey: true }), state)).toEqual({
      kind: 'volume',
      volume: 0.45,
    });
  });

  it('clamps the volume to the unit range', () => {
    expect(resolvePlaybackShortcut(input({ key: 'ArrowUp', ctrlKey: true }), { volume: 1, muted: false })).toEqual({
      kind: 'volume',
      volume: 1,
    });
    expect(
      resolvePlaybackShortcut(input({ key: 'ArrowDown', ctrlKey: true }), { volume: 0, muted: false }),
    ).toEqual({ kind: 'volume', volume: 0 });
  });

  it('toggles mute with Ctrl+M and follows the current mute state', () => {
    expect(resolvePlaybackShortcut(input({ key: 'm', ctrlKey: true }), state)).toEqual({
      kind: 'mute',
      muted: true,
    });
    expect(
      resolvePlaybackShortcut(input({ key: 'M', metaKey: true }), { volume: 0.5, muted: true }),
    ).toEqual({ kind: 'mute', muted: false });
  });

  it('handles media keys without modifiers', () => {
    expect(resolvePlaybackShortcut(input({ key: 'MediaPlayPause' }), state)).toEqual({ kind: 'toggle' });
    expect(resolvePlaybackShortcut(input({ key: 'MediaTrackNext' }), state)).toEqual({ kind: 'next' });
  });

  it('ignores keys typed into a text field', () => {
    expect(resolvePlaybackShortcut(input({ key: ' ', isEditableTarget: true }), state)).toBeNull();
    expect(
      resolvePlaybackShortcut(input({ key: 'm', ctrlKey: true, isEditableTarget: true }), state),
    ).toBeNull();
  });

  it('leaves plain arrows, shifted keys, and unrelated keys alone', () => {
    expect(resolvePlaybackShortcut(input({ key: 'ArrowRight' }), state)).toBeNull();
    expect(resolvePlaybackShortcut(input({ key: ' ', shiftKey: true }), state)).toBeNull();
    expect(resolvePlaybackShortcut(input({ key: 'k' }), state)).toBeNull();
    expect(resolvePlaybackShortcut(input({ key: ' ', ctrlKey: true }), state)).toBeNull();
  });
});
