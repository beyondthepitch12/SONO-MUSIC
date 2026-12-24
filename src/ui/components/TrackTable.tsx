/**
 * Track list.
 *
 * Columns show what is actually stored. A track whose file disappeared stays
 * listed with a "Missing file" badge so the user can see what changed instead of
 * watching rows vanish. Rows with a playable file start playback; the play button
 * in the first column is the keyboard path to the same action.
 */

import type { TrackId } from '@/core/ids';
import { formatDuration } from '@/core/time';
import type { Track } from '@/library';
import {
  displayAlbumTitle,
  displayArtistName,
  displayFormat,
  trackSubtitle,
} from '@/library/format';
import { Artwork } from '@/ui/components/Artwork';
import { Icon } from '@/ui/components/Icon';
import './TrackTable.css';

export interface TrackTableProps {
  readonly tracks: readonly Track[];
  /** Track the engine currently has loaded, if any. */
  readonly currentTrackId?: TrackId | null;
  readonly isPlaying?: boolean;
  /** False for files the audio engine cannot decode. */
  readonly isPlayable?: (track: Track) => boolean;
  readonly onPlay?: (track: Track) => void;
  /** Appends the track to the backend queue without starting it. */
  readonly onEnqueue?: (track: Track) => void;
}

export function TrackTable({
  tracks,
  currentTrackId = null,
  isPlaying = false,
  isPlayable,
  onPlay,
  onEnqueue,
}: TrackTableProps) {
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
            const playable = onPlay !== undefined && (isPlayable?.(track) ?? true);
            const isCurrent = currentTrackId === track.id;
            const rowClass = 'sono-tracks__row';

            return (
              <tr
                key={track.id}
                className={rowClass}
                data-current={isCurrent}
                data-missing={track.isMissing}
                data-playable={playable}
                onClick={playable ? () => onPlay?.(track) : undefined}
              >
                <td className="sono-tracks__index">
                  {playable ? (
                    <button
                      aria-label={
                        isCurrent && isPlaying ? `Pause ${track.title}` : `Play ${track.title}`
                      }
                      className="sono-tracks__play"
                      onClick={(event) => {
                        event.stopPropagation();
                        onPlay?.(track);
                      }}
                      type="button"
                    >
                      {isCurrent ? (
                        <Icon name={isPlaying ? 'volume' : 'pause'} size={12} />
                      ) : (
                        <Icon name="play" size={12} />
                      )}
                    </button>
                  ) : (
                    (track.trackNumber ?? '—')
                  )}
                </td>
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
                <td className="sono-tracks__duration">
                  <span>{formatDuration(track.durationMs)}</span>
                  {playable && onEnqueue !== undefined ? (
                    <button
                      aria-label={`Add ${track.title} to the queue`}
                      className="sono-tracks__queue"
                      onClick={(event) => {
                        event.stopPropagation();
                        onEnqueue(track);
                      }}
                      title="Add to queue"
                      type="button"
                    >
                      <Icon name="playlist" size={12} />
                    </button>
                  ) : null}
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}
