import { useEffect, useRef, useState } from 'react';

import { asTrackId, type TrackId } from '@/core/ids';
import { desktopLibrary } from '@/platform';
import { Icon } from '@/ui/components/Icon';
import { createArtworkCache } from '@/ui/components/artworkCache';
import './Artwork.css';

/**
 * Album or track artwork.
 *
 * `sm`, `md`, and `lg` are fixed boxes. `fill` takes the width of its parent and
 * is only correct where the parent already has a size, such as an album card: in
 * a flexible row the percentage resolves against the whole row and the square
 * aspect ratio then makes the cover taller than the row.
 *
 * The cache key includes the MIME type so a re-imported cover with a different
 * format cannot display stale bytes. Images load when they scroll into view;
 * tracks without embedded art keep the neutral SONO placeholder instead of a
 * generated image.
 */

const cache = createArtworkCache({
  load: async (key) => {
    const separator = key.indexOf('|');
    const trackId = key.slice(0, separator);
    const mime = key.slice(separator + 1);

    const result = await desktopLibrary.readArtwork(asTrackId(trackId));
    if (!result.ok) {
      throw result.error;
    }
    return URL.createObjectURL(new Blob([result.value], { type: mime }));
  },
  release: (url) => URL.revokeObjectURL(url),
  capacity: 64,
});

export type ArtworkSize = 'sm' | 'md' | 'lg' | 'fill';

export interface ArtworkProps {
  readonly trackId: TrackId | null;
  readonly mime: string | null;
  readonly hasArtwork: boolean;
  readonly size?: ArtworkSize;
  readonly alt?: string;
}

export function Artwork({ trackId, mime, hasArtwork, size = 'md', alt = '' }: ArtworkProps) {
  const canLoad = hasArtwork && trackId !== null;
  const cacheKey = trackId === null ? null : `${trackId}|${mime ?? ''}`;

  const hostRef = useRef<HTMLDivElement | null>(null);
  const [isVisible, setIsVisible] = useState(() => typeof IntersectionObserver === 'undefined');
  const [loaded, setLoaded] = useState<{ readonly key: string; readonly url: string } | null>(null);
  const [failedKey, setFailedKey] = useState<string | null>(null);

  const url = cacheKey !== null && loaded?.key === cacheKey ? loaded.url : null;
  const failed = cacheKey !== null && failedKey === cacheKey;

  useEffect(() => {
    if (!canLoad || isVisible) {
      return;
    }

    const element = hostRef.current;
    if (element === null || typeof IntersectionObserver === 'undefined') {
      return;
    }

    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) {
          setIsVisible(true);
          observer.disconnect();
        }
      },
      { rootMargin: '200px' },
    );

    observer.observe(element);
    return () => observer.disconnect();
  }, [canLoad, isVisible]);

  useEffect(() => {
    if (!canLoad || cacheKey === null || !isVisible) {
      return;
    }

    let cancelled = false;
    void cache
      .get(cacheKey)
      .then((loadedUrl) => {
        if (!cancelled) {
          setLoaded({ key: cacheKey, url: loadedUrl });
        }
      })
      .catch(() => {
        if (!cancelled) {
          setFailedKey(cacheKey);
        }
      });

    return () => {
      cancelled = true;
    };
  }, [canLoad, cacheKey, isVisible]);

  return (
    <div className="sono-artwork" data-size={size} ref={hostRef}>
      {url === null || failed ? (
        <span className="sono-artwork__placeholder" aria-hidden="true">
          <Icon name="note" size={size === 'sm' ? 14 : 18} />
        </span>
      ) : (
        <img className="sono-artwork__image" src={url} alt={alt} loading="lazy" />
      )}
    </div>
  );
}
