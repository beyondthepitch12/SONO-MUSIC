/**
 * Album grid.
 *
 * Albums are derived from the tracks SONO has imported, grouped by album title
 * and album artist. Compilation and untagged files land in an explicit "Unknown
 * album" group rather than a guessed one.
 */

import type { Album } from '@/library';
import { displayAlbumTitle, displayArtistName, trackCountLabel } from '@/library/format';
import { Artwork } from '@/ui/components/Artwork';
import './AlbumGrid.css';

export interface AlbumGridProps {
  readonly albums: readonly Album[];
}

export function AlbumGrid({ albums }: AlbumGridProps) {
  return (
    <ul className="sono-albums">
      {albums.map((album, index) => (
        <li
          key={`${album.title ?? 'unknown'}-${album.artistName ?? 'unknown'}-${index}`}
          className="sono-albums__item"
        >
          <Artwork
            hasArtwork={album.hasArtwork}
            mime={album.artworkMime}
            size="fill"
            trackId={album.artworkTrackId}
          />
          <p className="sono-albums__title">{displayAlbumTitle(album.title)}</p>
          <p className="sono-albums__meta">
            {displayArtistName(album.artistName)}
            <span className="sono-albums__divider" aria-hidden="true">
              ·
            </span>
            {trackCountLabel(album.trackCount)}
          </p>
        </li>
      ))}
    </ul>
  );
}
