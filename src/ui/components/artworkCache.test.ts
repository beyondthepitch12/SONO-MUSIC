import { describe, expect, it, vi } from 'vitest';

import { createArtworkCache } from '@/ui/components/artworkCache';

function createCache(capacity = 2) {
  const load = vi.fn(async (key: string) => `blob:${key}`);
  const release = vi.fn();
  return { cache: createArtworkCache({ load, release, capacity }), load, release };
}

describe('artwork cache', () => {
  it('loads an entry once and serves it from memory afterwards', async () => {
    const { cache, load } = createCache();

    await expect(cache.get('a|image/png')).resolves.toBe('blob:a|image/png');
    await expect(cache.get('a|image/png')).resolves.toBe('blob:a|image/png');

    expect(load).toHaveBeenCalledTimes(1);
    expect(cache.peek('a|image/png')).toBe('blob:a|image/png');
    expect(cache.size()).toBe(1);
  });

  it('shares one request between concurrent callers', async () => {
    const { cache, load } = createCache();

    const [first, second] = await Promise.all([cache.get('a|image/jpeg'), cache.get('a|image/jpeg')]);

    expect(first).toBe(second);
    expect(load).toHaveBeenCalledTimes(1);
  });

  it('evicts the least recently used entry and releases its URL', async () => {
    const { cache, release } = createCache(2);

    await cache.get('a|image/png');
    await cache.get('b|image/png');
    await cache.get('a|image/png'); // touch "a" so "b" becomes the oldest
    await cache.get('c|image/png');

    expect(cache.size()).toBe(2);
    expect(cache.peek('a|image/png')).toBe('blob:a|image/png');
    expect(cache.peek('b|image/png')).toBeNull();
    expect(release).toHaveBeenCalledWith('blob:b|image/png');
  });

  it('does not cache failed loads', async () => {
    const load = vi.fn(async () => {
      throw new Error('artwork missing');
    });
    const cache = createArtworkCache({ load, release: vi.fn(), capacity: 2 });

    await expect(cache.get('a|image/png')).rejects.toThrow('artwork missing');
    expect(cache.size()).toBe(0);

    await expect(cache.get('a|image/png')).rejects.toThrow('artwork missing');
    expect(load).toHaveBeenCalledTimes(2);
  });

  it('releases everything on clear', async () => {
    const { cache, release } = createCache(4);

    await cache.get('a|image/png');
    await cache.get('b|image/png');
    cache.clear();

    expect(release).toHaveBeenCalledTimes(2);
    expect(cache.size()).toBe(0);
  });
});
