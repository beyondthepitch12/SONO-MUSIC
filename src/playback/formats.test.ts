import { describe, expect, it } from 'vitest';

import { fileExtension, isPlayableFile } from '@/playback/formats';

const FORMATS = ['mp3', 'flac', 'wav', 'aiff', 'm4a', 'mp4', 'ogg', 'oga'];

describe('fileExtension', () => {
  it('reads the extension from POSIX and Windows paths', () => {
    expect(fileExtension('/music/Album/01 Track.mp3')).toBe('mp3');
    expect(fileExtension('C:\\Users\\me\\Music\\01 Track.FLAC')).toBe('flac');
  });

  it('returns null when there is no usable extension', () => {
    expect(fileExtension('/music/no-extension')).toBeNull();
    expect(fileExtension('/music/trailing.')).toBeNull();
    expect(fileExtension('/music/.hidden')).toBeNull();
  });
});

describe('isPlayableFile', () => {
  it('accepts the formats the engine decodes', () => {
    expect(isPlayableFile('/music/song.mp3', FORMATS)).toBe(true);
    expect(isPlayableFile('/music/song.OGG', FORMATS)).toBe(true);
  });

  it('rejects imported formats without a decoder', () => {
    expect(isPlayableFile('/music/song.opus', FORMATS)).toBe(false);
    expect(isPlayableFile('/music/song.ape', FORMATS)).toBe(false);
    expect(isPlayableFile('/music/song.aac', FORMATS)).toBe(false);
  });

  it('rejects everything while the format list is unknown', () => {
    expect(isPlayableFile('/music/song.mp3', [])).toBe(false);
  });
});
