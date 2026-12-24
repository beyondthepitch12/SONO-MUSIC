import { useState } from 'react';

import { formatDuration } from '@/core/time';
import { canControl, hasNext, hasPrevious } from '@/playback';
import { playbackActions, usePlayback } from '@/playback/store';
import { Artwork } from '@/ui/components/Artwork';
import { Icon } from '@/ui/components/Icon';

import './PlayerBar.css';

export interface PlayerBarProps {
  readonly isPanelOpen: boolean;
  readonly onTogglePanel: () => void;
}

function subtitleFor(track: { artistName: string | null; albumTitle: string | null } | null): string {
  if (track === null) {
    return 'Choose a track from your library';
  }
  const parts = [track.artistName, track.albumTitle].filter(
    (part): part is string => part !== null && part.length > 0,
  );
  return parts.length > 0 ? parts.join(' · ') : 'Unknown artist';
}

/**
 * Persistent player bar.
 *
 * Every control reflects backend state. The position shown comes from the audio
 * worker; while the user drags the seek bar the draft value is shown locally and
 * sent once on release, so the slider does not fight the position updates.
 */
export function PlayerBar({ isPanelOpen, onTogglePanel }: PlayerBarProps) {
  const { playback, actionError, pending, unavailable } = usePlayback();
  const [seekDraft, setSeekDraft] = useState<number | null>(null);
  const [volumeDraft, setVolumeDraft] = useState<number | null>(null);

  const track = playback.track;
  const duration = playback.durationMs;
  const position = seekDraft ?? playback.positionMs;
  const volume = volumeDraft ?? (playback.muted ? 0 : playback.volume);
  const isPlaying = playback.status === 'playing';
  const canPlay = canControl(playback) && !pending && !unavailable;
  const canSeek = canPlay && duration !== null && duration > 0;
  const hasTrack = track !== null;

  const message = unavailable
    ? 'Playback needs the SONO desktop app. The browser preview has no audio engine.'
    : (actionError?.message ?? playback.error?.message ?? null);

  function commitSeek(): void {
    if (seekDraft === null) {
      return;
    }
    void playbackActions.seek(seekDraft);
    setSeekDraft(null);
  }

  function commitVolume(): void {
    if (volumeDraft === null) {
      return;
    }
    void playbackActions.setVolume(volumeDraft);
    setVolumeDraft(null);
  }

  return (
    <footer className="sono-player">
      <div className="sono-player__now">
        {hasTrack ? (
          <Artwork
            alt=""
            hasArtwork={track.hasArtwork}
            mime={track.artworkMime}
            size="md"
            trackId={track.trackId}
          />
        ) : (
          <div className="sono-player__art">
            <Icon name="note" size={18} />
          </div>
        )}
        <div className="sono-player__meta">
          <span className="sono-player__title">{track?.title ?? 'Nothing playing'}</span>
          <span className="sono-player__subtitle">{subtitleFor(track)}</span>
        </div>
      </div>

      <div className="sono-player__center">
        <div className="sono-player__transport">
          <button
            aria-label="Previous track"
            className="sono-control"
            disabled={!canPlay}
            onClick={() => void playbackActions.previous()}
            title={hasPrevious(playback) ? 'Previous track' : 'Restart this track'}
            type="button"
          >
            <Icon name="skip-back" size={16} />
          </button>
          <button
            aria-label={isPlaying ? 'Pause' : 'Play'}
            className="sono-control sono-control--primary"
            disabled={!canPlay}
            onClick={() => void playbackActions.toggle()}
            title={isPlaying ? 'Pause' : 'Play'}
            type="button"
          >
            <Icon name={isPlaying ? 'pause' : 'play'} size={16} />
          </button>
          <button
            aria-label="Next track"
            className="sono-control"
            disabled={!canPlay || !hasNext(playback)}
            onClick={() => void playbackActions.next()}
            title="Next track"
            type="button"
          >
            <Icon name="skip-forward" size={16} />
          </button>
        </div>

        <div className="sono-player__timeline">
          <span className="sono-player__time">{formatDuration(position)}</span>
          <input
            aria-label="Seek position"
            aria-valuetext={`${formatDuration(position)} of ${formatDuration(duration)}`}
            className="sono-slider sono-player__slider"
            disabled={!canSeek}
            max={duration ?? 0}
            min={0}
            onChange={(event) => setSeekDraft(Number(event.target.value))}
            onKeyUp={commitSeek}
            onPointerUp={commitSeek}
            step={250}
            type="range"
            value={Math.min(position, duration ?? 0)}
          />
          <span className="sono-player__time">{formatDuration(duration)}</span>
        </div>
      </div>

      <div className="sono-player__actions">
        {pending ? <span className="sono-player__status">Working…</span> : null}
        <button
          aria-label={playback.muted ? 'Unmute' : 'Mute'}
          aria-pressed={playback.muted}
          className="sono-control"
          disabled={!hasTrack || unavailable}
          onClick={() => void playbackActions.setMuted(!playback.muted)}
          title={playback.muted ? 'Unmute' : 'Mute'}
          type="button"
        >
          <Icon name="volume" size={16} />
        </button>
        <input
          aria-label="Volume"
          aria-valuetext={`${Math.round(volume * 100)}%`}
          className="sono-slider sono-player__volume"
          disabled={!hasTrack || unavailable}
          max={1}
          min={0}
          onChange={(event) => setVolumeDraft(Number(event.target.value))}
          onKeyUp={commitVolume}
          onPointerUp={commitVolume}
          step={0.01}
          type="range"
          value={volume}
        />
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

      {message !== null ? (
        <p className="sono-player__message" role="status">
          {message}
          {actionError !== null ? (
            <button
              className="sono-player__dismiss"
              onClick={playbackActions.dismissError}
              type="button"
            >
              Dismiss
            </button>
          ) : null}
        </p>
      ) : null}
    </footer>
  );
}
