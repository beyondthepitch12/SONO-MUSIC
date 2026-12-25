import { canControl, type PlaybackState } from '@/playback';

/**
 * Rules for the player bar controls.
 *
 * Availability is a property of what the backend can act on, never of whether a
 * command happens to be in flight. Disabling a control for the length of a
 * command round-trip makes the OS replace the pointer with the "not allowed"
 * cursor under the mouse and swallows the clicks made during that window, which
 * reads as a frozen button. Commands are de-duplicated in the store instead.
 */

export interface ControlAvailability {
  /** Transport buttons: play, pause, previous, next. */
  readonly transport: boolean;
  readonly seek: boolean;
  /** Volume is independent of the queue: it can be set before anything plays. */
  readonly volume: boolean;
}

export function controlAvailability(
  state: PlaybackState,
  unavailable: boolean,
): ControlAvailability {
  if (unavailable) {
    return { transport: false, seek: false, volume: false };
  }
  const transport = canControl(state);
  return {
    transport,
    seek: transport && state.durationMs !== null && state.durationMs > 0,
    volume: true,
  };
}

/**
 * What the volume slider shows. A local draft wins over the backend value so the
 * thumb follows the pointer, and so a change made while muted stays visible until
 * the backend answers instead of snapping back to zero.
 */
export function displayedVolume(
  volume: number,
  muted: boolean,
  draft: number | null,
): number {
  return draft ?? (muted ? 0 : volume);
}

/**
 * Choosing a volume while muted means the user wants to hear it, so the commit
 * unmutes first. Without this the slider moves, the backend stores the new
 * volume, and the audio stays silent, which is indistinguishable from a broken
 * volume control.
 */
/**
 * What the volume control actually moves. In system mode the slider and the mute
 * button drive the Windows master volume, which every application on the machine
 * shares, so the tooltip has to say so instead of implying a per-app level.
 */
export function volumeLabel(source: PlaybackState['volumeSource']): string {
  return source === 'system'
    ? 'Windows volume: this changes the whole PC'
    : 'Volume for this app';
}

export function muteLabel(source: PlaybackState['volumeSource']): string {
  return source === 'system' ? 'Mute Windows: this mutes the whole PC' : 'Mute';
}

export function needsUnmute(volume: number, muted: boolean): boolean {
  return muted && volume > 0;
}
