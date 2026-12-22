import { formatDuration } from '@/core/time';
import { INITIAL_PLAYBACK_STATE } from '@/playback';
import { Icon } from '@/ui/components/Icon';

import './PlayerBar.css';

export interface PlayerBarProps {
  readonly isPanelOpen: boolean;
  readonly onTogglePanel: () => void;
}

/**
 * Persistent player bar.
 *
 * The transport controls are rendered disabled on purpose: there is no audio
 * engine yet, and SONO must never look like it is playing something it is not.
 */
export function PlayerBar({ isPanelOpen, onTogglePanel }: PlayerBarProps) {
  const playback = INITIAL_PLAYBACK_STATE;
  const unavailableHint = 'Playback engine arrives in Milestone 3.';

  return (
    <footer className="sono-player">
      <div className="sono-player__now">
        <div className="sono-player__art">
          <Icon name="note" size={18} />
        </div>
        <div className="sono-player__meta">
          <span className="sono-player__title">Nothing playing</span>
          <span className="sono-player__subtitle">Load music to start listening</span>
        </div>
      </div>

      <div className="sono-player__center">
        <div className="sono-player__transport">
          <button aria-label="Previous track" className="sono-control" disabled title={unavailableHint} type="button">
            <Icon name="skip-back" size={16} />
          </button>
          <button
            aria-label="Play"
            className="sono-control sono-control--primary"
            disabled
            title={unavailableHint}
            type="button"
          >
            <Icon name="play" size={16} />
          </button>
          <button aria-label="Next track" className="sono-control" disabled title={unavailableHint} type="button">
            <Icon name="skip-forward" size={16} />
          </button>
        </div>

        <div className="sono-player__timeline">
          <span className="sono-player__time">{formatDuration(playback.positionMs)}</span>
          <div aria-hidden="true" className="sono-player__rail">
            <div className="sono-player__rail-fill" />
          </div>
          <span className="sono-player__time">{formatDuration(playback.durationMs)}</span>
        </div>
      </div>

      <div className="sono-player__actions">
        <button aria-label="Volume" className="sono-control" disabled title={unavailableHint} type="button">
          <Icon name="volume" size={16} />
        </button>
        <button
          aria-label={isPanelOpen ? 'Hide now playing panel' : 'Show now playing panel'}
          aria-pressed={isPanelOpen}
          className="sono-control"
          onClick={onTogglePanel}
          title={isPanelOpen ? 'Hide now playing panel' : 'Show now playing panel'}
          type="button"
        >
          <Icon name="panel-right" size={16} />
        </button>
      </div>
    </footer>
  );
}
