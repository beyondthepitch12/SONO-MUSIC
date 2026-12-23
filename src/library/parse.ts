/**
 * Validation for payloads crossing the IPC boundary.
 *
 * Rust and TypeScript must agree on shapes. If the backend changes a field, the
 * failure surfaces here with a readable message instead of rendering `undefined`
 * inside the library UI.
 */

import { SonoError, toSonoError, type SonoErrorCode } from '@/core/errors';
import { asTrackId } from '@/core/ids';
import type {
  Album,
  Artist,
  ImportPhase,
  ImportProgress,
  ImportSummary,
  LibraryFolder,
  Track,
  TrackPage,
} from '@/library';

type Payload = Record<string, unknown>;

function fail(expected: string): never {
  throw new SonoError(
    'platform-unavailable',
    `The SONO backend returned an unexpected ${expected} payload.`,
  );
}

function asRecord(value: unknown, expected: string): Payload {
  if (typeof value !== 'object' || value === null) {
    fail(expected);
  }
  return value as Payload;
}

function asString(record: Payload, key: string, expected: string): string {
  const value = record[key];
  if (typeof value !== 'string') {
    fail(expected);
  }
  return value;
}

function asOptionalString(record: Payload, key: string): string | null {
  const value = record[key];
  return typeof value === 'string' && value.length > 0 ? value : null;
}

function asNumber(record: Payload, key: string, expected: string): number {
  const value = record[key];
  if (typeof value !== 'number' || !Number.isFinite(value)) {
    fail(expected);
  }
  return value;
}

function asOptionalNumber(record: Payload, key: string): number | null {
  const value = record[key];
  return typeof value === 'number' && Number.isFinite(value) ? value : null;
}

function asBoolean(record: Payload, key: string, expected: string): boolean {
  const value = record[key];
  if (typeof value !== 'boolean') {
    fail(expected);
  }
  return value;
}

function asArray(value: unknown, expected: string): readonly unknown[] {
  if (!Array.isArray(value)) {
    fail(expected);
  }
  return value;
}

export function parseTrack(value: unknown): Track {
  const expected = 'track';
  const record = asRecord(value, expected);

  return {
    id: asTrackId(asString(record, 'id', expected)),
    title: asString(record, 'title', expected),
    artistName: asOptionalString(record, 'artistName'),
    albumTitle: asOptionalString(record, 'albumTitle'),
    albumArtist: asOptionalString(record, 'albumArtist'),
    durationMs: asOptionalNumber(record, 'durationMs'),
    trackNumber: asOptionalNumber(record, 'trackNumber'),
    discNumber: asOptionalNumber(record, 'discNumber'),
    genre: asOptionalString(record, 'genre'),
    releaseYear: asOptionalNumber(record, 'releaseYear'),
    format: asOptionalString(record, 'format'),
    bitrateKbps: asOptionalNumber(record, 'bitrateKbps'),
    sampleRateHz: asOptionalNumber(record, 'sampleRateHz'),
    filePath: asString(record, 'filePath', expected),
    artworkMime: asOptionalString(record, 'artworkMime'),
    hasArtwork: asBoolean(record, 'hasArtwork', expected),
    isMissing: asBoolean(record, 'isMissing', expected),
    addedAt: asNumber(record, 'addedAt', expected),
  };
}

export function parseTrackPage(value: unknown): TrackPage {
  const expected = 'track page';
  const record = asRecord(value, expected);
  const tracks = asArray(record['tracks'], expected).map(parseTrack);

  return {
    tracks,
    total: asNumber(record, 'total', expected),
  };
}

export function parseAlbum(value: unknown): Album {
  const expected = 'album';
  const record = asRecord(value, expected);
  const artworkTrackId = asOptionalString(record, 'artworkTrackId');

  return {
    title: asOptionalString(record, 'title'),
    artistName: asOptionalString(record, 'artistName'),
    trackCount: asNumber(record, 'trackCount', expected),
    year: asOptionalNumber(record, 'year'),
    artworkTrackId: artworkTrackId === null ? null : asTrackId(artworkTrackId),
    hasArtwork: asBoolean(record, 'hasArtwork', expected),
    artworkMime: asOptionalString(record, 'artworkMime'),
  };
}

export function parseArtist(value: unknown): Artist {
  const expected = 'artist';
  const record = asRecord(value, expected);

  return {
    name: asOptionalString(record, 'name'),
    trackCount: asNumber(record, 'trackCount', expected),
    albumCount: asNumber(record, 'albumCount', expected),
  };
}

export function parseLibraryFolder(value: unknown): LibraryFolder {
  const expected = 'library folder';
  const record = asRecord(value, expected);

  return {
    path: asString(record, 'path', expected),
    addedAt: asNumber(record, 'addedAt', expected),
    lastScannedAt: asOptionalNumber(record, 'lastScannedAt'),
    isMissing: asBoolean(record, 'isMissing', expected),
    trackCount: asNumber(record, 'trackCount', expected),
  };
}

export function parseImportSummary(value: unknown): ImportSummary {
  const expected = 'import summary';
  const record = asRecord(value, expected);

  const failures = asArray(record['failures'], expected).map((entry) => {
    const failure = asRecord(entry, expected);
    return {
      path: asString(failure, 'path', expected),
      reason: asString(failure, 'reason', expected),
    };
  });

  return {
    discovered: asNumber(record, 'discovered', expected),
    imported: asNumber(record, 'imported', expected),
    updated: asNumber(record, 'updated', expected),
    skipped: asNumber(record, 'skipped', expected),
    failed: asNumber(record, 'failed', expected),
    ignored: asNumber(record, 'ignored', expected),
    cancelled: asBoolean(record, 'cancelled', expected),
    incompleteScans: asNumber(record, 'incompleteScans', expected),
    failures,
  };
}

function parsePhase(value: unknown): ImportPhase {
  switch (value) {
    case 'scanning':
    case 'importing':
    case 'finishing':
      return value;
    default:
      fail('import progress');
  }
}

export function parseImportProgress(value: unknown): ImportProgress {
  const expected = 'import progress';
  const record = asRecord(value, expected);

  return {
    phase: parsePhase(record['phase']),
    processed: asNumber(record, 'processed', expected),
    total: asNumber(record, 'total', expected),
    imported: asNumber(record, 'imported', expected),
    updated: asNumber(record, 'updated', expected),
    skipped: asNumber(record, 'skipped', expected),
    failed: asNumber(record, 'failed', expected),
    currentFile: asOptionalString(record, 'currentFile'),
  };
}

const KNOWN_CODES: readonly SonoErrorCode[] = [
  'invalid-input',
  'storage-unavailable',
  'platform-unavailable',
  'import-in-progress',
  'artwork-not-found',
  'unsupported-file',
];

/** Maps a rejected command into a `SonoError`, keeping the backend's code. */
export function parseIpcError(cause: unknown): SonoError {
  if (typeof cause === 'object' && cause !== null) {
    const record = cause as Payload;
    const code = record['code'];
    const message = record['message'];

    if (typeof message === 'string' && message.length > 0) {
      const mapped = KNOWN_CODES.find((known) => known === code) ?? 'unknown';
      return new SonoError(mapped, message, { cause });
    }
  }

  return toSonoError(cause);
}
