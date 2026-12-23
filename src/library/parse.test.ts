import { describe, expect, it } from 'vitest';

import { SonoError } from '@/core/errors';
import {
  parseAlbum,
  parseArtist,
  parseImportProgress,
  parseImportSummary,
  parseIpcError,
  parseLibraryFolder,
  parseTrack,
  parseTrackPage,
} from '@/library/parse';

const rawTrack = {
  id: 'track-1',
  title: 'Midnight Drive',
  artistName: 'Nova Lane',
  albumTitle: 'Night Signals',
  albumArtist: 'Nova Lane',
  durationMs: 245_000,
  trackNumber: 3,
  discNumber: 1,
  genre: 'Synthwave',
  releaseYear: 2021,
  format: 'FLAC',
  bitrateKbps: 900,
  sampleRateHz: 44_100,
  filePath: '/music/night-signals/03 midnight drive.flac',
  artworkMime: 'image/png',
  hasArtwork: true,
  isMissing: false,
  addedAt: 1_700_000_000_000,
};

describe('parseTrack', () => {
  it('accepts a payload that matches the Rust DTO', () => {
    const track = parseTrack(rawTrack);

    expect(track.id).toBe('track-1');
    expect(track.title).toBe('Midnight Drive');
    expect(track.artistName).toBe('Nova Lane');
    expect(track.durationMs).toBe(245_000);
    expect(track.hasArtwork).toBe(true);
    expect(track.isMissing).toBe(false);
  });

  it('keeps unknown fields as null', () => {
    const track = parseTrack({
      ...rawTrack,
      artistName: null,
      albumTitle: null,
      durationMs: null,
      artworkMime: null,
      hasArtwork: false,
    });

    expect(track.artistName).toBeNull();
    expect(track.albumTitle).toBeNull();
    expect(track.durationMs).toBeNull();
    expect(track.artworkMime).toBeNull();
    expect(track.hasArtwork).toBe(false);
  });

  it('rejects a payload with a missing or mistyped field', () => {
    expect(() => parseTrack(null)).toThrow(SonoError);
    expect(() => parseTrack({ ...rawTrack, title: undefined })).toThrow(/track payload/);
    expect(() => parseTrack({ ...rawTrack, addedAt: 'yesterday' })).toThrow(/track payload/);
    expect(() => parseTrack({ ...rawTrack, hasArtwork: 'yes' })).toThrow(/track payload/);
  });
});

describe('parseTrackPage', () => {
  it('reads the tracks and the total', () => {
    const page = parseTrackPage({ tracks: [rawTrack], total: 12 });

    expect(page.tracks).toHaveLength(1);
    expect(page.total).toBe(12);
  });

  it('rejects a non-array track list', () => {
    expect(() => parseTrackPage({ tracks: 'none', total: 0 })).toThrow(/track page/);
  });
});

describe('parseAlbum, parseArtist, parseLibraryFolder', () => {
  it('maps album artwork references', () => {
    const album = parseAlbum({
      title: 'Night Signals',
      artistName: 'Nova Lane',
      trackCount: 8,
      year: 2021,
      artworkTrackId: 'track-1',
      hasArtwork: true,
      artworkMime: 'image/png',
    });

    expect(album.artworkTrackId).toBe('track-1');
    expect(album.trackCount).toBe(8);
    expect(album.hasArtwork).toBe(true);
  });

  it('accepts albums without artwork', () => {
    const album = parseAlbum({
      title: null,
      artistName: null,
      trackCount: 2,
      year: null,
      artworkTrackId: null,
      hasArtwork: false,
      artworkMime: null,
    });

    expect(album.artworkTrackId).toBeNull();
    expect(album.title).toBeNull();
  });

  it('reads artist counts', () => {
    const artist = parseArtist({ name: null, trackCount: 4, albumCount: 2 });

    expect(artist.name).toBeNull();
    expect(artist.trackCount).toBe(4);
    expect(artist.albumCount).toBe(2);
  });

  it('reads folder scan state', () => {
    const folder = parseLibraryFolder({
      path: '/music',
      addedAt: 10,
      lastScannedAt: 20,
      isMissing: false,
      trackCount: 7,
    });

    expect(folder.path).toBe('/music');
    expect(folder.lastScannedAt).toBe(20);
    expect(folder.isMissing).toBe(false);
    expect(folder.trackCount).toBe(7);
  });

  it('treats a never-scanned folder as null', () => {
    expect(
      parseLibraryFolder({ path: '/music', addedAt: 10, lastScannedAt: null, isMissing: false, trackCount: 0 })
        .lastScannedAt,
    ).toBeNull();
  });
});

describe('parseImportSummary and parseImportProgress', () => {
  it('reads the real import counts, including failures', () => {
    const summary = parseImportSummary({
      discovered: 10,
      imported: 6,
      updated: 1,
      skipped: 2,
      failed: 1,
      ignored: 3,
      cancelled: false,
      incompleteScans: 0,
      failures: [{ path: '/music/broken.mp3', reason: 'Could not read audio metadata' }],
    });

    expect(summary.imported).toBe(6);
    expect(summary.ignored).toBe(3);
    expect(summary.incompleteScans).toBe(0);
    expect(summary.failures[0]?.path).toBe('/music/broken.mp3');
  });

  it('surfaces an incomplete scan instead of hiding it', () => {
    const summary = parseImportSummary({
      discovered: 2,
      imported: 0,
      updated: 0,
      skipped: 0,
      failed: 1,
      ignored: 0,
      cancelled: true,
      incompleteScans: 1,
      failures: [{ path: '/music/locked', reason: 'Could not read folder entry: denied' }],
    });

    expect(summary.cancelled).toBe(true);
    expect(summary.incompleteScans).toBe(1);
  });

  it('rejects a summary that omits the incomplete scan count', () => {
    expect(() =>
      parseImportSummary({
        discovered: 1,
        imported: 1,
        updated: 0,
        skipped: 0,
        failed: 0,
        ignored: 0,
        cancelled: false,
        failures: [],
      }),
    ).toThrow(/import summary/);
  });

  it('reads progress events and their phase', () => {
    const progress = parseImportProgress({
      phase: 'importing',
      processed: 4,
      total: 10,
      imported: 3,
      updated: 0,
      skipped: 1,
      failed: 0,
      currentFile: '/music/a.flac',
    });

    expect(progress.phase).toBe('importing');
    expect(progress.currentFile).toBe('/music/a.flac');
  });

  it('rejects an unknown phase so silent stalls are visible', () => {
    expect(() =>
      parseImportProgress({
        phase: 'downloading',
        processed: 0,
        total: 0,
        imported: 0,
        updated: 0,
        skipped: 0,
        failed: 0,
        currentFile: null,
      }),
    ).toThrow(/import progress/);
  });
});

describe('parseIpcError', () => {
  it('keeps the backend error code', () => {
    const error = parseIpcError({ code: 'artwork-not-found', message: 'No artwork' });

    expect(error).toBeInstanceOf(SonoError);
    expect(error.code).toBe('artwork-not-found');
    expect(error.message).toBe('No artwork');
  });

  it('falls back to "unknown" for an unrecognised code', () => {
    expect(parseIpcError({ code: 'meltdown', message: 'Something happened' }).code).toBe('unknown');
  });

  it('wraps values that are not backend errors', () => {
    expect(parseIpcError(new Error('boom')).message).toBe('boom');
    expect(parseIpcError('plain text').message).toBe('plain text');
  });
});
