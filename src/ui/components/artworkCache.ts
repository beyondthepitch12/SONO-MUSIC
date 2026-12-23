/**
 * Bounded cache for artwork object URLs.
 *
 * Cover art is read through IPC as bytes and turned into a blob URL. A grid of
 * albums would otherwise re-read and leak URLs, so entries are cached in least
 * recently used order and released when evicted.
 */

export interface ArtworkCacheOptions {
  /** Loads an entry and returns the URL to display. */
  readonly load: (key: string) => Promise<string>;
  /** Frees a URL that is no longer cached (for example `URL.revokeObjectURL`). */
  readonly release: (url: string) => void;
  readonly capacity?: number;
}

export interface ArtworkCache {
  get(key: string): Promise<string>;
  /** Already-resolved URL for a key, or null while it is still loading. */
  peek(key: string): string | null;
  size(): number;
  clear(): void;
}

export function createArtworkCache({
  load,
  release,
  capacity = 48,
}: ArtworkCacheOptions): ArtworkCache {
  const resolved = new Map<string, string>();
  const pending = new Map<string, Promise<string>>();

  const trim = () => {
    while (resolved.size > capacity) {
      const oldest = resolved.entries().next();
      if (oldest.done) {
        return;
      }
      const [key, url] = oldest.value;
      resolved.delete(key);
      release(url);
    }
  };

  return {
    get(key) {
      const cached = resolved.get(key);
      if (cached !== undefined) {
        // Re-insert so the most recently used entry sits last.
        resolved.delete(key);
        resolved.set(key, cached);
        return Promise.resolve(cached);
      }

      const inFlight = pending.get(key);
      if (inFlight !== undefined) {
        return inFlight;
      }

      const promise = load(key)
        .then((url) => {
          pending.delete(key);
          resolved.set(key, url);
          trim();
          return url;
        })
        .catch((error: unknown) => {
          pending.delete(key);
          throw error;
        });

      pending.set(key, promise);
      return promise;
    },

    peek(key) {
      return resolved.get(key) ?? null;
    },

    size() {
      return resolved.size;
    },

    clear() {
      for (const url of resolved.values()) {
        release(url);
      }
      resolved.clear();
      pending.clear();
    },
  };
}
