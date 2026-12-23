import { describe, expect, it } from 'vitest';

import {
  displayAlbumTitle,
  displayArtistName,
  displayBitrate,
  displayFormat,
  displaySampleRate,
  displayYear,
  shortenPath,
  trackCountLabel,
  trackSubtitle,
  UNKNOWN_ALBUM,
  UNKNOWN_ARTIST,
  UNKNOWN_VALUE,
} from '@/library/format';

describe('metadata display fallbacks', () => {
  it('labels missing artists and albums instead of inventing names', () => {
    expect(displayArtistName(null)).toBe(UNKNOWN_ARTIST);
    expect(displayArtistName('   ')).toBe(UNKNOWN_ARTIST);
    expect(displayAlbumTitle(undefined)).toBe(UNKNOWN_ALBUM);
    expect(displayAlbumTitle('  ')).toBe(UNKNOWN_ALBUM);
  });

  it('keeps real values intact', () => {
    expect(displayArtistName('Nova Lane')).toBe('Nova Lane');
    expect(displayAlbumTitle('Night Signals')).toBe('Night Signals');
  });

  it('normalises the container name', () => {
    expect(displayFormat('flac')).toBe('FLAC');
    expect(displayFormat(null)).toBe(UNKNOWN_VALUE);
  });

  it('never claims a bitrate or sample rate it does not have', () => {
    expect(displayBitrate(320)).toBe('320 kbps');
    expect(displayBitrate(null)).toBe(UNKNOWN_VALUE);
    expect(displayBitrate(0)).toBe(UNKNOWN_VALUE);
    expect(displaySampleRate(44100)).toBe('44.1 kHz');
    expect(displaySampleRate(48000)).toBe('48 kHz');
    expect(displaySampleRate(null)).toBe(UNKNOWN_VALUE);
    expect(displayYear(null)).toBe(UNKNOWN_VALUE);
    expect(displayYear(2021)).toBe('2021');
  });
});

describe('trackSubtitle', () => {
  it('combines the album and format that exist', () => {
    expect(trackSubtitle({ albumTitle: 'Night Signals', format: 'flac' })).toBe(
      'Night Signals · FLAC',
    );
  });

  it('omits missing parts rather than padding with placeholders', () => {
    expect(trackSubtitle({ albumTitle: null, format: 'mp3' })).toBe('MP3');
    expect(trackSubtitle({ albumTitle: 'Night Signals', format: null })).toBe('Night Signals');
    expect(trackSubtitle({ albumTitle: null, format: null })).toBe('');
  });
});

describe('counts and paths', () => {
  it('pluralises counts', () => {
    expect(trackCountLabel(1)).toBe('1 track');
    expect(trackCountLabel(2)).toBe('2 tracks');
  });

  it('shortens long paths while keeping the file name visible', () => {
    const path = '/music/library/artist/album/01 - a very long track title indeed.flac';
    const shortened = shortenPath(path, 30);

    expect(shortened.length).toBeLessThanOrEqual(30);
    expect(shortened.startsWith('…')).toBe(true);
    expect(shortened.endsWith('.flac')).toBe(true);
  });

  it('leaves short paths alone', () => {
    expect(shortenPath('/music/a.flac', 40)).toBe('/music/a.flac');
  });
});
