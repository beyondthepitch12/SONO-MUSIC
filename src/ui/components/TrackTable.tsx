/**
 * Track list.
 *
 * Columns show what is actually stored. A track whose file disappeared stays
 * listed with a "Missing file" badge so the user can see what changed instead of
 * watching rows vanish. Rows are not clickable: playback arrives in Milestone 3.
 */

import { formatDuration } from '@/core/time';
import type { Track } from '@/library';
import {
  displayAlbumTitle,
  displayArtistName,
  displayFormat,
  trackSubtitle,
} from '@/library/format';
import { Artwork } from '@/ui/components/Artwork';
import './TrackTable.css';

export interface TrackTableProps {
  readonly tracks: readonly Track[];
}

export function TrackTable({ tracks }: TrackTableProps) {
  return (
    <div className="sono-tracks__scroll">
      <table className="sono-tracks">
        <thead>
          <tr>
            <th scope="col" className="sono-tracks__index">
              #
            </th>
            <th scope="col">Title</th>
            <th scope="col" className="sono-tracks__artist">
              Artist
            </th>
            <th scope="col" className="sono-tracks__album">
              Album
            </th>
            <th scope="col" className="sono-tracks__format">
              Format
            </th>
            <th scope="col" className="sono-tracks__duration">
              Length
            </th>
          </tr>
        </thead>
        <tbody>
          {tracks.map((track) => {
            const subtitle = trackSubtitle(track);

            return (
              <tr key={track.id} className="sono-tracks__row" data-missing={track.isMissing}>
                <td className="sono-tracks__index">{track.trackNumber ?? '—'}</td>
                <td>
                  <div className="sono-tracks__title-cell">
                    <Artwork
                      hasArtwork={track.hasArtwork}
                      mime={track.artworkMime}
                      size="sm"
                      trackId={track.id}
                    />
                    <div className="sono-tracks__title-text">
                      <span className="sono-tracks__title">{track.title}</span>
                      {subtitle.length > 0 ? (
                        <span className="sono-tracks__subtitle">{subtitle}</span>
                      ) : null}
                    </div>
                    {track.isMissing ? (
                      <span className="sono-badge sono-badge--warning">Missing file</span>
                    ) : null}
                  </div>
                </td>
                <td className="sono-tracks__artist">{displayArtistName(track.artistName)}</td>
                <td className="sono-tracks__album">{displayAlbumTitle(track.albumTitle)}</td>
                <td className="sono-tracks__format">{displayFormat(track.format)}</td>
                <td className="sono-tracks__duration">{formatDuration(track.durationMs)}</td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}
