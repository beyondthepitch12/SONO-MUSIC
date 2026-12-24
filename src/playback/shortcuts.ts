/**
 * Transport keyboard shortcuts.
 *
 * `resolvePlaybackShortcut` is pure so the mapping is unit tested without a DOM.
 * The hook only wires it to `window`, and it never steals keys from a text field
 * or from a focused button (where Space and Enter already mean "activate").
 */

import { useEffect, useRef } from 'react';

import { playbackActions, usePlayback } from '@/playback/store';
import type { PlaybackState } from '@/playback';

export type PlaybackShortcutAction =
  | { readonly kind: 'toggle' }
  | { readonly kind: 'next' }
  | { readonly kind: 'previous' }
  | { readonly kind: 'volume'; readonly volume: number }
  | { readonly kind: 'mute'; readonly muted: boolean };

export interface ShortcutInput {
  readonly key: string;
  readonly ctrlKey: boolean;
  readonly metaKey: boolean;
  readonly altKey: boolean;
  readonly shiftKey: boolean;
  /** True when focus is in a text field, select, or other editable element. */
  readonly isEditableTarget: boolean;
}

const VOLUME_STEP = 0.05;

function clampVolume(volume: number): number {
  return Math.round(Math.min(1, Math.max(0, volume)) * 100) / 100;
}

export function resolvePlaybackShortcut(
  input: ShortcutInput,
  state: Pick<PlaybackState, 'volume' | 'muted'>,
): PlaybackShortcutAction | null {
  if (input.isEditableTarget || input.altKey || input.shiftKey) {
    return null;
  }

  const modified = input.ctrlKey || input.metaKey;

  switch (input.key) {
    case ' ':
    case 'Spacebar':
      return modified ? null : { kind: 'toggle' };
    case 'MediaPlayPause':
      return { kind: 'toggle' };
    case 'MediaTrackNext':
      return { kind: 'next' };
    case 'MediaTrackPrevious':
      return { kind: 'previous' };
    case 'ArrowRight':
      return modified ? { kind: 'next' } : null;
    case 'ArrowLeft':
      return modified ? { kind: 'previous' } : null;
    case 'ArrowUp':
      return modified ? { kind: 'volume', volume: clampVolume(state.volume + VOLUME_STEP) } : null;
    case 'ArrowDown':
      return modified ? { kind: 'volume', volume: clampVolume(state.volume - VOLUME_STEP) } : null;
    case 'm':
    case 'M':
      return modified ? { kind: 'mute', muted: !state.muted } : null;
    default:
      return null;
  }
}

/** Shortcut list for documentation and UI hints. */
export const PLAYBACK_SHORTCUTS: readonly { readonly keys: string; readonly action: string }[] = [
  { keys: 'Space', action: 'Play or pause' },
  { keys: 'Ctrl + →', action: 'Next track' },
  { keys: 'Ctrl + ←', action: 'Previous track (or restart)' },
  { keys: 'Ctrl + ↑ / ↓', action: 'Volume up or down' },
  { keys: 'Ctrl + M', action: 'Mute or unmute' },
];

function isEditableTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) {
    return false;
  }
  if (target.isContentEditable) {
    return true;
  }
  const tag = target.tagName;
  if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') {
    return true;
  }
  // A focused button or link already reacts to Space and Enter.
  return target.closest('button, a, [role="button"], [role="slider"]') !== null;
}

export function usePlaybackShortcuts(): void {
  const { playback } = usePlayback();
  const latest = useRef(playback);

  useEffect(() => {
    latest.current = playback;
  }, [playback]);

  useEffect(() => {
    function onKeyDown(event: KeyboardEvent): void {
      const action = resolvePlaybackShortcut(
        {
          key: event.key,
          ctrlKey: event.ctrlKey,
          metaKey: event.metaKey,
          altKey: event.altKey,
          shiftKey: event.shiftKey,
          isEditableTarget: isEditableTarget(event.target),
        },
        latest.current,
      );

      if (action === null) {
        return;
      }

      event.preventDefault();
      switch (action.kind) {
        case 'toggle':
          void playbackActions.toggle();
          break;
        case 'next':
          void playbackActions.next();
          break;
        case 'previous':
          void playbackActions.previous();
          break;
        case 'volume':
          void playbackActions.setVolume(action.volume);
          break;
        case 'mute':
          void playbackActions.setMuted(action.muted);
          break;
      }
    }

    window.addEventListener('keydown', onKeyDown);
    return () => {
      window.removeEventListener('keydown', onKeyDown);
    };
  }, []);
}
