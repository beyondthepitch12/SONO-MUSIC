/**
 * Time helpers for display only. Playback timing itself belongs to the audio
 * engine, which is not implemented in this milestone.
 */

const UNKNOWN_DURATION = '--:--';

/** Formats a duration as `m:ss`, or `h:mm:ss` when it reaches an hour. */
export function formatDuration(durationMs: number | null | undefined): string {
  if (durationMs === null || durationMs === undefined || !Number.isFinite(durationMs) || durationMs < 0) {
    return UNKNOWN_DURATION;
  }

  const totalSeconds = Math.floor(durationMs / 1000);
  const seconds = totalSeconds % 60;
  const minutes = Math.floor(totalSeconds / 60) % 60;
  const hours = Math.floor(totalSeconds / 3600);

  const paddedSeconds = String(seconds).padStart(2, '0');

  if (hours > 0) {
    return `${hours}:${String(minutes).padStart(2, '0')}:${paddedSeconds}`;
  }
  return `${minutes}:${paddedSeconds}`;
}

/** Formats a duration as a short human sentence, e.g. `12 min` or `1 hr 4 min`. */
export function formatDurationLabel(durationMs: number | null | undefined): string {
  if (durationMs === null || durationMs === undefined || !Number.isFinite(durationMs) || durationMs <= 0) {
    return 'Unknown length';
  }

  const totalMinutes = Math.max(1, Math.round(durationMs / 60_000));
  if (totalMinutes < 60) {
    return `${totalMinutes} min`;
  }

  const hours = Math.floor(totalMinutes / 60);
  const minutes = totalMinutes % 60;
  return minutes === 0 ? `${hours} hr` : `${hours} hr ${minutes} min`;
}

/** Formats a stored timestamp for a quiet metadata line. */
export function formatDateTime(timestampMs: number | null | undefined): string {
  if (timestampMs === null || timestampMs === undefined || !Number.isFinite(timestampMs) || timestampMs <= 0) {
    return 'unknown time';
  }

  const date = new Date(timestampMs);
  if (Number.isNaN(date.getTime())) {
    return 'unknown time';
  }

  return date.toLocaleString(undefined, {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  });
}
