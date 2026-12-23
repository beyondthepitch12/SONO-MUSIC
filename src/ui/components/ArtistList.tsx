/**
 * Artist list.
 *
 * Counts come from the library query. Artists without a tag are grouped under
 * "Unknown artist" so their tracks stay reachable.
 */

import type { Artist } from '@/library';
import { albumCountLabel, displayArtistName, trackCountLabel } from '@/library/format';
import './ArtistList.css';

export interface ArtistListProps {
  readonly artists: readonly Artist[];
}

export function ArtistList({ artists }: ArtistListProps) {
  return (
    <ul className="sono-artists">
      {artists.map((artist, index) => (
        <li key={`${artist.name ?? 'unknown'}-${index}`} className="sono-artists__item">
          <span className="sono-artists__initial" aria-hidden="true">
            {(artist.name?.trim() ?? '?').charAt(0).toUpperCase()}
          </span>
          <span className="sono-artists__name">{displayArtistName(artist.name)}</span>
          <span className="sono-artists__meta">
            {trackCountLabel(artist.trackCount)}
            <span aria-hidden="true"> · </span>
            {albumCountLabel(artist.albumCount)}
          </span>
        </li>
      ))}
    </ul>
  );
}
