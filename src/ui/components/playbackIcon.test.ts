import { describe, expect, it } from 'vitest';

import { playButtonIcon } from '@/ui/components/playbackIcon';

describe('playButtonIcon', () => {
  it('offers pause while the current track is playing', () => {
    expect(playButtonIcon(true, true)).toBe('pause');
  });

  it('offers play for a current track that is paused', () => {
    expect(playButtonIcon(true, false)).toBe('play');
  });

  it('offers play for every row that is not the current track', () => {
    expect(playButtonIcon(false, false)).toBe('play');
    expect(playButtonIcon(false, true)).toBe('play');
  });
});
