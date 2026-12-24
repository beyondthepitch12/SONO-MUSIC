import { formatDuration } from '@/core/time';
import { PLAYBACK_SHORTCUTS } from '@/playback/shortcuts';
import { playbackActions, usePlayback } from '@/playback/store';
import { Artwork } from '@/ui/components/Artwork';
import { Icon } from '@/ui/components/Icon';

import './NowPlayingPanel.css';

export interface NowPlayingPanelProps {
  readonly onClose: () => void;
}

/**
 * Now playing and the queue.
 *
 * The queue is the backend's queue, in the backend's order. Clicking a row asks
 * the engine to start that entry; removing one asks the engine to drop it. When
 * the current track is removed the engine stops, so the panel shows the idle
 * state instead of pretending the next track took over.
 */
export function NowPlayingPanel({ onClose }: NowPlayingPanelProps) {
  const { playback } = usePlayback();
  const track = playback.track;
  const queueCount = playback.queue.length;
  const queueLabel = queueCount === 1 ? '1 track' : `${queueCount} tracks`;

  return (
    <aside aria-label="Now playing" className="sono-panel">
      <div className="sono-panel__header">
        <h2 className="sono-panel__title">Now playing</h2>
        <button aria-label="Close now playing panel" className="sono-control" onClick={onClose} type="button">
          <Icon name="close" size={16} />
        </button>
      </div>

      <div className="sono-panel__body">
        <div className="sono-panel__artwork">
          {track !== null ? (
            <Artwork
              alt=""
              hasArtwork={track.hasArtwork}
              mime={track.artworkMime}
              size="lg"
              trackId={track.trackId}
            />
          ) : (
            <Icon name="note" size={28} />
          )}
        </div>

        <div>
          <p className="sono-panel__track">{track?.title ?? 'Nothing playing'}</p>
          <p className="sono-panel__artist">
            {track === null
              ? 'Choose a track from your library to start listening.'
              : [track.artistName, track.albumTitle].filter((part) => part !== null).join(' · ') ||
                'Unknown artist'}
          </p>
          {playback.error !== null ? (
            <p className="sono-panel__error" role="status">
              {playback.error.message}
            </p>
          ) : null}
        </div>

        <section className="sono-panel__section">
          <div className="sono-panel__section-head">
            <h3 className="sono-panel__section-title">Queue</h3>
            <span className="sono-panel__count">{queueLabel}</span>
            {queueCount > 0 ? (
              <button
                className="sono-panel__link"
                onClick={() => void playbackActions.clearQueue()}
                type="button"
              >
                Clear
              </button>
            ) : null}
          </div>

          {queueCount === 0 ? (
            <p className="sono-panel__hint">
              The queue is empty. Choose a track in the library to start playing.
            </p>
          ) : (
            <ol className="sono-queue">
              {playback.queue.map((entry, index) => (
                <li
                  aria-current={playback.queueIndex === index ? 'true' : undefined}
                  className="sono-queue__row"
                  data-current={playback.queueIndex === index}
                  key={`${entry.trackId}-${index}`}
                >
                  <button
                    className="sono-queue__play"
                    onClick={() => void playbackActions.playQueueIndex(index)}
                    title={`Play ${entry.title}`}
                    type="button"
                  >
                    <span className="sono-queue__index">
                      {playback.queueIndex === index ? (
                        <Icon name={playback.status === 'playing' ? 'volume' : 'pause'} size={12} />
                      ) : (
                        index + 1
                      )}
                    </span>
                    <span className="sono-queue__text">
                      <span className="sono-queue__title">{entry.title}</span>
                      <span className="sono-queue__artist">
                        {entry.artistName ?? 'Unknown artist'}
                      </span>
                    </span>
                    <span className="sono-queue__duration">{formatDuration(entry.durationMs)}</span>
                  </button>
                  <button
                    aria-label={`Remove ${entry.title} from the queue`}
                    className="sono-queue__remove"
                    onClick={() => void playbackActions.removeFromQueue(index)}
                    title="Remove from queue"
                    type="button"
                  >
                    <Icon name="close" size={12} />
                  </button>
                </li>
              ))}
            </ol>
          )}
        </section>

        <section className="sono-panel__section">
          <h3 className="sono-panel__section-title">Lyrics</h3>
          <p className="sono-panel__hint">Lyrics are not available yet. Support arrives in Milestone 6.</p>
        </section>

        <section className="sono-panel__section">
          <h3 className="sono-panel__section-title">Shortcuts</h3>
          <dl className="sono-shortcuts">
            {PLAYBACK_SHORTCUTS.map((shortcut) => (
              <div className="sono-shortcuts__row" key={shortcut.keys}>
                <dt className="sono-shortcuts__keys">{shortcut.keys}</dt>
                <dd className="sono-shortcuts__action">{shortcut.action}</dd>
              </div>
            ))}
          </dl>
        </section>
      </div>
    </aside>
  );
}
