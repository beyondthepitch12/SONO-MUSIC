/**
 * Display fallbacks for missing metadata.
 *
 * SONO never invents an artist, album, or length. When a field is absent the UI
 * says "Unknown artist" or "—" and keeps the track visible under that label.
 */

import type { Track } from '@/library';

export const UNKNOWN_ARTIST = 'Unknown artist';
export const UNKNOWN_ALBUM = 'Unknown album';
export const UNKNOWN_VALUE = '—';

export function displayArtistName(name: string | null | undefined): string {
  const trimmed = name?.trim();
  return trimmed ? trimmed : UNKNOWN_ARTIST;
}

export function displayAlbumTitle(title: string | null | undefined): string {
  const trimmed = title?.trim();
  return trimmed ? trimmed : UNKNOWN_ALBUM;
}

export function displayFormat(format: string | null | undefined): string {
  const trimmed = format?.trim();
  return trimmed ? trimmed.toUpperCase() : UNKNOWN_VALUE;
}

export function displayBitrate(bitrateKbps: number | null | undefined): string {
  if (bitrateKbps === null || bitrateKbps === undefined || !Number.isFinite(bitrateKbps) || bitrateKbps <= 0) {
    return UNKNOWN_VALUE;
  }
  return `${Math.round(bitrateKbps)} kbps`;
}

export function displaySampleRate(sampleRateHz: number | null | undefined): string {
  if (
    sampleRateHz === null ||
    sampleRateHz === undefined ||
    !Number.isFinite(sampleRateHz) ||
    sampleRateHz <= 0
  ) {
    return UNKNOWN_VALUE;
  }
  const kilohertz = sampleRateHz / 1000;
  return `${Number.isInteger(kilohertz) ? kilohertz : kilohertz.toFixed(1)} kHz`;
}

export function displayYear(year: number | null | undefined): string {
  return year === null || year === undefined || !Number.isFinite(year) ? UNKNOWN_VALUE : String(year);
}

/** Secondary line for a track: album, then format. Empty when nothing is known. */
export function trackSubtitle(track: Pick<Track, 'albumTitle' | 'format'>): string {
  const parts = [
    track.albumTitle?.trim() ? track.albumTitle.trim() : null,
    track.format?.trim() ? track.format.trim().toUpperCase() : null,
  ].filter((part): part is string => part !== null);

  return parts.join(' · ');
}

export function trackCountLabel(count: number): string {
  if (count === 1) {
    return '1 track';
  }
  return `${count} tracks`;
}

export function albumCountLabel(count: number): string {
  if (count === 1) {
    return '1 album';
  }
  return `${count} albums`;
}

/** Shortens an absolute path for display without hiding which file it is. */
export function shortenPath(path: string, maxLength = 64): string {
  if (path.length <= maxLength) {
    return path;
  }
  const keep = Math.max(8, Math.floor((maxLength - 1) / 2));
  return `…${path.slice(-keep)}`;
}
