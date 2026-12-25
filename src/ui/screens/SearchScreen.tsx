import { useCallback, useMemo, useState } from 'react';

import type { Track } from '@/library';
import { useDebouncedValue, useLibrary } from '@/library/hooks';
import { isPlayableFile } from '@/playback/formats';
import { playbackActions, useSupportedPlaybackFormats } from '@/playback/store';
import { useTrackPlay } from '@/playback/useTrackPlay';
import { AlbumGrid } from '@/ui/components/AlbumGrid';
import { ArtistList } from '@/ui/components/ArtistList';
import { EmptyState } from '@/ui/components/EmptyState';
import { Icon } from '@/ui/components/Icon';
import { TrackTable } from '@/ui/components/TrackTable';
import './SearchScreen.css';

const RESULT_LIMIT = 25;

/**
 * Search across the local library.
 *
 * Only files SONO has imported are searched: title, artist, and album tags. There
 * is no remote search, no provider fan-out, and no suggestion list built from
 * anything but your own files.
 */
export function SearchScreen() {
  const [input, setInput] = useState('');
  const search = useDebouncedValue(input, 200);
  const query = useMemo(
    () => ({ search, sortBy: 'title' as const, direction: 'asc' as const }),
    [search],
  );

  const library = useLibrary(query);
  const formats = useSupportedPlaybackFormats();
  const isPlayableTrack = useCallback(
    (track: Track) => !track.isMissing && isPlayableFile(track.filePath, formats),
    [formats],
  );
  const playableIds = useMemo(
    () => library.tracks.filter(isPlayableTrack).map((track) => track.id),
    [library.tracks, isPlayableTrack],
  );
  const playback = useTrackPlay(playableIds);
  const term = search.trim();
  const hasTerm = term.length > 0;
  const albumResults = library.albums.slice(0, RESULT_LIMIT);
  const artistResults = library.artists.slice(0, RESULT_LIMIT);

  return (
    <div className="sono-search">
      <label className="sono-field sono-search__field">
        <Icon name="search" size={16} />
        <input
          type="search"
          value={input}
          placeholder="Search titles, artists, and albums"
          aria-label="Search your library"
          onChange={(event) => setInput(event.target.value)}
        />
      </label>

      {library.status === 'error' && library.error !== null && library.error.code === 'platform-unavailable' ? (
        <EmptyState
          description={library.error.message}
          note="Browser preview"
          title="Open SONO on the desktop"
        />
      ) : null}

      {library.status === 'error' &&
      library.error !== null &&
      library.error.code !== 'platform-unavailable' ? (
        <div className="sono-alert" role="alert">
          <p className="sono-alert__title">Search is unavailable</p>
          <p className="sono-alert__body">{library.error.message}</p>
          <div className="sono-alert__actions">
            <button
              type="button"
              className="sono-button sono-button--small"
              onClick={library.refresh}
            >
              Try again
            </button>
          </div>
        </div>
      ) : null}

      {!hasTerm ? (
        <EmptyState
          description="Playlists and the player arrive in later milestones, but search already works against the music you have imported. Start typing a title, artist, or album."
          note="Local library only"
          title="Search your music"
        />
      ) : null}

      {hasTerm && library.status === 'loading' ? (
        <p className="sono-search__status" role="status">
          Searching…
        </p>
      ) : null}

      {hasTerm && library.status === 'ready' ? (
        <div className="sono-search__results">
          <p className="sono-search__summary">
            {library.total === 0
              ? `No tracks match “${term}”`
              : `${library.total} ${library.total === 1 ? 'track' : 'tracks'} match “${term}”`}
          </p>

          {library.tracks.length > 0 ? (
            <section className="sono-section">
              <h2 className="sono-section__title">Tracks</h2>
              <TrackTable
                currentTrackId={playback.currentTrackId}
                isPlayable={isPlayableTrack}
                isPlaying={playback.isPlaying}
                onEnqueue={(track) => void playbackActions.enqueue([track.id])}
                onPlay={(track) => playback.play(track.id)}
                tracks={library.tracks}
              />
            </section>
          ) : null}

          {albumResults.length > 0 ? (
            <section className="sono-section">
              <h2 className="sono-section__title">Albums</h2>
              <AlbumGrid albums={albumResults} />
            </section>
          ) : null}

          {artistResults.length > 0 ? (
            <section className="sono-section">
              <h2 className="sono-section__title">Artists</h2>
              <ArtistList artists={artistResults} />
            </section>
          ) : null}
        </div>
      ) : null}
    </div>
  );
}
