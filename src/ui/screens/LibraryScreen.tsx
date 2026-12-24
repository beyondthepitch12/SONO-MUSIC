import { useCallback, useMemo, useState } from 'react';

import type { SortDirection, Track, TrackSortField } from '@/library';
import {
  DEFAULT_LIBRARY_QUERY,
  useDebouncedValue,
  useLibrary,
  useLibraryImport,
} from '@/library/hooks';
import { isPlayableFile } from '@/playback/formats';
import { playbackActions, useSupportedPlaybackFormats } from '@/playback/store';
import { useTrackPlay } from '@/playback/useTrackPlay';
import { AlbumGrid } from '@/ui/components/AlbumGrid';
import { ArtistList } from '@/ui/components/ArtistList';
import { EmptyState } from '@/ui/components/EmptyState';
import { FolderList } from '@/ui/components/FolderList';
import { Icon } from '@/ui/components/Icon';
import { ImportStatus } from '@/ui/components/ImportStatus';
import { TrackTable } from '@/ui/components/TrackTable';
import './LibraryScreen.css';

type LibraryView = 'tracks' | 'albums' | 'artists' | 'folders';

const VIEWS: readonly { readonly id: LibraryView; readonly label: string }[] = [
  { id: 'tracks', label: 'Tracks' },
  { id: 'albums', label: 'Albums' },
  { id: 'artists', label: 'Artists' },
  { id: 'folders', label: 'Folders' },
];

const SORT_OPTIONS: readonly { readonly value: TrackSortField; readonly label: string }[] = [
  { value: 'title', label: 'Title' },
  { value: 'artist', label: 'Artist' },
  { value: 'album', label: 'Album' },
  { value: 'addedAt', label: 'Date added' },
  { value: 'duration', label: 'Length' },
];

/**
 * Local library.
 *
 * Everything shown here is read from the SQLite library the Rust core maintains.
 * There are no sample rows and no play buttons: playback is not implemented yet,
 * so the screen does not pretend otherwise.
 */
export function LibraryScreen() {
  const [view, setView] = useState<LibraryView>('tracks');
  const [searchInput, setSearchInput] = useState('');
  const [sortBy, setSortBy] = useState<TrackSortField>(DEFAULT_LIBRARY_QUERY.sortBy);
  const [direction, setDirection] = useState<SortDirection>(DEFAULT_LIBRARY_QUERY.direction);

  const search = useDebouncedValue(searchInput, 200);
  const query = useMemo(() => ({ search, sortBy, direction }), [search, sortBy, direction]);

  const library = useLibrary(query);
  const importer = useLibraryImport(library.refresh);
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

  const hasSearch = search.trim().length > 0;
  const isBrowserPreview = library.error?.code === 'platform-unavailable';
  const isBusy = importer.isRunning;
  const trackLabel = library.total === 1 ? '1 track' : `${library.total} tracks`;
  const folderLabel =
    library.folders.length === 1 ? '1 folder' : `${library.folders.length} folders`;

  return (
    <div className="sono-library">
      <div className="sono-library__actions">
        <button
          type="button"
          className="sono-button sono-button--primary"
          onClick={() => void importer.importFiles()}
          disabled={isBusy}
        >
          Import music
        </button>
        <button
          type="button"
          className="sono-button"
          onClick={() => void importer.addFolder()}
          disabled={isBusy}
        >
          Add folder
        </button>
        <button
          type="button"
          className="sono-button"
          onClick={() => void playbackActions.playTracks(playableIds, 0)}
          disabled={playableIds.length === 0}
          title="Plays the tracks listed here, in the current order"
        >
          Play all
        </button>
        <button
          type="button"
          className="sono-button sono-button--ghost"
          onClick={() => void importer.rescanAll()}
          disabled={isBusy || library.folders.length === 0}
        >
          Rescan library
        </button>
      </div>

      <ImportStatus
        error={importer.error}
        isRunning={importer.isRunning}
        onCancel={() => void importer.cancel()}
        onDismiss={importer.dismiss}
        progress={importer.progress}
        summary={importer.summary}
      />

      <div className="sono-library__toolbar">
        <div className="sono-tabs" role="tablist" aria-label="Library view">
          {VIEWS.map((entry) => (
            <button
              key={entry.id}
              type="button"
              role="tab"
              className="sono-tabs__tab"
              aria-selected={view === entry.id}
              onClick={() => setView(entry.id)}
            >
              {entry.label}
            </button>
          ))}
        </div>

        <div className="sono-library__filters">
          <label className="sono-field">
            <Icon name="search" size={14} />
            <input
              type="search"
              value={searchInput}
              placeholder="Search your library"
              aria-label="Search your library"
              onChange={(event) => setSearchInput(event.target.value)}
            />
          </label>

          {view === 'tracks' ? (
            <>
              <label className="sono-library__sort">
                <span className="sono-visually-hidden">Sort tracks by</span>
                <select
                  className="sono-select"
                  value={sortBy}
                  onChange={(event) => setSortBy(event.target.value as TrackSortField)}
                >
                  {SORT_OPTIONS.map((option) => (
                    <option key={option.value} value={option.value}>
                      {option.label}
                    </option>
                  ))}
                </select>
              </label>
              <button
                type="button"
                className="sono-button sono-button--ghost sono-button--small"
                onClick={() => setDirection(direction === 'asc' ? 'desc' : 'asc')}
                aria-label={direction === 'asc' ? 'Sorted ascending' : 'Sorted descending'}
                title={direction === 'asc' ? 'Ascending' : 'Descending'}
              >
                {direction === 'asc' ? 'Asc' : 'Desc'}
              </button>
            </>
          ) : null}
        </div>
      </div>

      {library.status === 'loading' ? (
        <p className="sono-library__status" role="status">
          Reading your library…
        </p>
      ) : null}

      {library.status === 'error' && library.error !== null ? (
        isBrowserPreview ? (
          <EmptyState
            description={library.error.message}
            note="Browser preview"
            title="Open SONO on the desktop"
          />
        ) : (
          <div className="sono-alert" role="alert">
            <p className="sono-alert__title">The library could not be read</p>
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
        )
      ) : null}

      {library.status === 'ready' ? (
        <div className="sono-library__content">
          {view === 'tracks' ? (
            library.tracks.length === 0 ? (
              hasSearch ? (
                <EmptyState
                  description="No title, artist, or album in the library contains that text. Clear the search to see everything again."
                  title="Nothing matches that search"
                />
              ) : (
                <EmptyState
                  description="SONO has not imported any music on this device yet. Use Import music to add files, or Add folder to scan a folder. Everything stays on this computer."
                  note="Nothing is added automatically"
                  title="Your library is empty"
                />
              )
            ) : (
              <TrackTable
                currentTrackId={playback.currentTrackId}
                isPlayable={isPlayableTrack}
                isPlaying={playback.isPlaying}
                onEnqueue={(track) => void playbackActions.enqueue([track.id])}
                onPlay={(track) => playback.play(track.id)}
                tracks={library.tracks}
              />
            )
          ) : null}

          {view === 'albums' ? (
            library.albums.length === 0 ? (
              <EmptyState
                description="Albums appear here once tracks with album tags are in the library."
                title="No albums yet"
              />
            ) : (
              <AlbumGrid albums={library.albums} />
            )
          ) : null}

          {view === 'artists' ? (
            library.artists.length === 0 ? (
              <EmptyState
                description="Artists are grouped from the artist tags of imported tracks. Files without a tag appear under Unknown artist."
                title="No artists yet"
              />
            ) : (
              <ArtistList artists={library.artists} />
            )
          ) : null}

          {view === 'folders' ? (
            library.folders.length === 0 ? (
              <EmptyState
                description="Add a folder to remember it between launches, then rescan it whenever your files change."
                note="Scanning reads tags only"
                title="No music folders"
              />
            ) : (
              <FolderList
                disabled={isBusy}
                folders={library.folders}
                onRemove={(path) => void importer.removeFolder(path)}
                onRescan={(path) => void importer.rescanFolder(path)}
              />
            )
          ) : null}
        </div>
      ) : null}

      {library.status === 'ready' ? (
        <footer className="sono-library__footer">
          <span>
            {trackLabel} · {folderLabel}
          </span>
          {library.hasMore ? (
            <button
              type="button"
              className="sono-button sono-button--small"
              onClick={library.loadMore}
              disabled={library.isLoadingMore}
            >
              {library.isLoadingMore
                ? 'Loading…'
                : `Load more (${library.total - library.tracks.length})`}
            </button>
          ) : null}
        </footer>
      ) : null}

      <p className="sono-note sono-library__note">
        SONO reads tags and audio properties from the files you choose. Imports never modify or move
        your music, and files that disappear are marked missing instead of being deleted from the
        library.
      </p>
    </div>
  );
}
