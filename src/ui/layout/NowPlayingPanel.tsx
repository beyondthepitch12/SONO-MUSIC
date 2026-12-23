import { INITIAL_PLAYBACK_STATE } from '@/playback';
import { Icon } from '@/ui/components/Icon';

import './NowPlayingPanel.css';

export interface NowPlayingPanelProps {
  readonly onClose: () => void;
}

export function NowPlayingPanel({ onClose }: NowPlayingPanelProps) {
  const playback = INITIAL_PLAYBACK_STATE;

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
          <Icon name="note" size={28} />
        </div>

        <div>
          <p className="sono-panel__track">{playback.trackId === null ? 'Nothing playing' : 'Track loaded'}</p>
          <p className="sono-panel__artist">Choose a track once your library is indexed.</p>
        </div>

        <section className="sono-panel__section">
          <h3 className="sono-panel__section-title">Queue</h3>
          <p className="sono-panel__hint">The queue is empty. Queue management arrives in Milestone 3.</p>
        </section>

        <section className="sono-panel__section">
          <h3 className="sono-panel__section-title">Lyrics</h3>
          <p className="sono-panel__hint">Lyrics are not available yet. Support arrives in Milestone 6.</p>
        </section>
      </div>
    </aside>
  );
}
