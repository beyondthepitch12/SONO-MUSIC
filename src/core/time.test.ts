import { describe, expect, it } from 'vitest';

import { formatDuration, formatDurationLabel } from '@/core/time';

describe('formatDuration', () => {
  it('formats sub-hour durations as m:ss', () => {
    expect(formatDuration(0)).toBe('0:00');
    expect(formatDuration(1_000)).toBe('0:01');
    expect(formatDuration(225_000)).toBe('3:45');
    expect(formatDuration(599_999)).toBe('9:59');
  });

  it('formats hour-long durations as h:mm:ss', () => {
    expect(formatDuration(3_600_000)).toBe('1:00:00');
    expect(formatDuration(3_845_000)).toBe('1:04:05');
  });

  it('reports unknown durations honestly', () => {
    expect(formatDuration(null)).toBe('--:--');
    expect(formatDuration(undefined)).toBe('--:--');
    expect(formatDuration(Number.NaN)).toBe('--:--');
    expect(formatDuration(-1)).toBe('--:--');
  });
});

describe('formatDurationLabel', () => {
  it('rounds to a readable minute count', () => {
    expect(formatDurationLabel(60_000)).toBe('1 min');
    expect(formatDurationLabel(12 * 60_000)).toBe('12 min');
    expect(formatDurationLabel(64 * 60_000)).toBe('1 hr 4 min');
    expect(formatDurationLabel(120 * 60_000)).toBe('2 hr');
  });

  it('never invents a length for unknown input', () => {
    expect(formatDurationLabel(null)).toBe('Unknown length');
    expect(formatDurationLabel(0)).toBe('Unknown length');
  });
});
