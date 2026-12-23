/**
 * React state for the library screens.
 *
 * Reads go through the `LibraryService` contract, so the UI logic stays testable
 * and the platform boundary stays in `@/platform`. Imports run one job at a time
 * and report real counts: nothing here predicts what the files contain.
 */

import { useCallback, useEffect, useRef, useState } from 'react';

import type { SonoError } from '@/core/errors';
import type { Result } from '@/core/result';
import type {
  Album,
  Artist,
  ImportProgress,
  ImportSummary,
  LibraryFolder,
  LibraryService,
  SearchQuery,
  SortDirection,
  Track,
  TrackQuery,
  TrackSortField,
} from '@/library';
import { desktopLibrary, pickAudioFiles, pickMusicFolder } from '@/platform';

export type LibraryStatus = 'loading' | 'ready' | 'error';

export interface LibraryQuery {
  readonly search: string;
  readonly sortBy: TrackSortField;
  readonly direction: SortDirection;
}

export const DEFAULT_LIBRARY_QUERY: LibraryQuery = {
  search: '',
  sortBy: 'title',
  direction: 'asc',
};

export interface LibraryView {
  readonly status: LibraryStatus;
  readonly tracks: readonly Track[];
  readonly total: number;
  readonly albums: readonly Album[];
  readonly artists: readonly Artist[];
  readonly folders: readonly LibraryFolder[];
  readonly error: SonoError | null;
  readonly isLoadingMore: boolean;
  readonly hasMore: boolean;
  readonly refresh: () => void;
  readonly loadMore: () => void;
}

const PAGE_SIZE = 100;
const GROUP_LIMIT = 200;

function normaliseSearch(search: string): string | undefined {
  const trimmed = search.trim();
  return trimmed.length === 0 ? undefined : trimmed;
}

// `exactOptionalPropertyTypes` forbids passing `undefined` for an optional key,
// so query objects are built with the key present only when it has a value.
function buildTrackQuery(
  search: string | undefined,
  sortBy: TrackSortField,
  direction: SortDirection,
  limit: number,
  offset: number,
): TrackQuery {
  return search === undefined
    ? { sortBy, direction, limit, offset }
    : { search, sortBy, direction, limit, offset };
}

function buildSearchQuery(search: string | undefined, limit: number): SearchQuery {
  return search === undefined ? { limit } : { search, limit };
}

function dedupeById(tracks: readonly Track[]): readonly Track[] {
  const seen = new Set<string>();
  const result: Track[] = [];
  for (const track of tracks) {
    if (!seen.has(track.id)) {
      seen.add(track.id);
      result.push(track);
    }
  }
  return result;
}

/**
 * Loads tracks, albums, artists, and folders for one query.
 *
 * Grouped views are capped by `GROUP_LIMIT`; the tracks view pages through the
 * library with `loadMore` so a 50,000-file collection stays responsive.
 */
export function useLibrary(
  query: LibraryQuery,
  service: LibraryService = desktopLibrary,
): LibraryView {
  const [status, setStatus] = useState<LibraryStatus>('loading');
  const [tracks, setTracks] = useState<readonly Track[]>([]);
  const [total, setTotal] = useState(0);
  const [albums, setAlbums] = useState<readonly Album[]>([]);
  const [artists, setArtists] = useState<readonly Artist[]>([]);
  const [folders, setFolders] = useState<readonly LibraryFolder[]>([]);
  const [error, setError] = useState<SonoError | null>(null);
  const [isLoadingMore, setIsLoadingMore] = useState(false);
  const [reloadToken, setReloadToken] = useState(0);

  const search = normaliseSearch(query.search);
  const { sortBy, direction } = query;

  useEffect(() => {
    let cancelled = false;

    const load = async () => {
      const [trackPage, albumList, artistList, folderList] = await Promise.all([
        service.listTracks(buildTrackQuery(search, sortBy, direction, PAGE_SIZE, 0)),
        service.listAlbums(buildSearchQuery(search, GROUP_LIMIT)),
        service.listArtists(buildSearchQuery(search, GROUP_LIMIT)),
        service.listFolders(),
      ]);

      if (cancelled) {
        return;
      }

      const failure = [trackPage, albumList, artistList, folderList].find((result) => !result.ok);
      if (failure !== undefined && !failure.ok) {
        setError(failure.error);
        setStatus('error');
        return;
      }
      if (!trackPage.ok || !albumList.ok || !artistList.ok || !folderList.ok) {
        return;
      }

      setError(null);
      setTracks(trackPage.value.tracks);
      setTotal(trackPage.value.total);
      setAlbums(albumList.value);
      setArtists(artistList.value);
      setFolders(folderList.value);
      setStatus('ready');
    };

    void load();

    return () => {
      cancelled = true;
    };
  }, [service, search, sortBy, direction, reloadToken]);

  const refresh = useCallback(() => {
    setReloadToken((token) => token + 1);
  }, []);

  const loadMore = useCallback(() => {
    if (isLoadingMore || tracks.length >= total) {
      return;
    }

    setIsLoadingMore(true);
    void service
      .listTracks(buildTrackQuery(search, sortBy, direction, PAGE_SIZE, tracks.length))
      .then((page) => {
        if (!page.ok) {
          setError(page.error);
          setStatus('error');
          return;
        }
        setTracks((current) => dedupeById([...current, ...page.value.tracks]));
        setTotal(page.value.total);
      })
      .finally(() => {
        setIsLoadingMore(false);
      });
  }, [direction, isLoadingMore, search, service, sortBy, total, tracks.length]);

  return {
    status,
    tracks,
    total,
    albums,
    artists,
    folders,
    error,
    isLoadingMore,
    hasMore: tracks.length < total,
    refresh,
    loadMore,
  };
}

export interface ImportController {
  readonly isRunning: boolean;
  readonly progress: ImportProgress | null;
  readonly summary: ImportSummary | null;
  readonly error: SonoError | null;
  /** Opens the native file picker, then imports the chosen files. */
  readonly importFiles: () => Promise<void>;
  /** Opens the native folder picker, registers that folder, then scans it. */
  readonly addFolder: () => Promise<void>;
  readonly rescanAll: () => Promise<void>;
  readonly rescanFolder: (path: string) => Promise<void>;
  readonly removeFolder: (path: string) => Promise<void>;
  readonly cancel: () => Promise<void>;
  readonly dismiss: () => void;
}

/**
 * One import job at a time. `onFinished` fires after a job that changed the
 * library, so screens can refresh their queries.
 */
export function useLibraryImport(
  onFinished: () => void,
  service: LibraryService = desktopLibrary,
): ImportController {
  const [isRunning, setIsRunning] = useState(false);
  const [progress, setProgress] = useState<ImportProgress | null>(null);
  const [summary, setSummary] = useState<ImportSummary | null>(null);
  const [error, setError] = useState<SonoError | null>(null);
  const finishedRef = useRef(onFinished);
  const runningRef = useRef(false);

  useEffect(() => {
    finishedRef.current = onFinished;
  }, [onFinished]);

  useEffect(() => service.onImportProgress(setProgress), [service]);

  const run = useCallback(async (job: () => Promise<Result<ImportSummary, SonoError>>) => {
    if (runningRef.current) {
      return;
    }

    runningRef.current = true;
    setIsRunning(true);
    setError(null);
    setProgress(null);

    try {
      const outcome = await job();
      if (!outcome.ok) {
        setError(outcome.error);
        return;
      }
      setSummary(outcome.value);
      if (outcome.value.imported > 0 || outcome.value.updated > 0) {
        finishedRef.current();
      }
    } finally {
      runningRef.current = false;
      setIsRunning(false);
      setProgress(null);
    }
  }, []);

  const importFiles = useCallback(async () => {
    const formats = await service.supportedFormats();
    if (!formats.ok) {
      setError(formats.error);
      return;
    }

    const selection = await pickAudioFiles(formats.value);
    if (!selection.ok) {
      setError(selection.error);
      return;
    }
    if (selection.value.paths.length === 0) {
      return;
    }

    const paths = selection.value.paths;
    await run(() => service.importPaths(paths));
  }, [run, service]);

  const addFolder = useCallback(async () => {
    const selection = await pickMusicFolder();
    if (!selection.ok) {
      setError(selection.error);
      return;
    }
    if (selection.value === null) {
      return;
    }

    const path = selection.value;
    const registered = await service.addFolder(path);
    if (!registered.ok) {
      setError(registered.error);
      return;
    }

    await run(() => service.rescanFolder(path));
  }, [run, service]);

  const rescanAll = useCallback(async () => {
    await run(() => service.rescanAll());
  }, [run, service]);

  const rescanFolder = useCallback(
    async (path: string) => {
      await run(() => service.rescanFolder(path));
    },
    [run, service],
  );

  const removeFolder = useCallback(
    async (path: string) => {
      if (runningRef.current) {
        return;
      }

      runningRef.current = true;
      setIsRunning(true);
      setError(null);
      try {
        const removed = await service.removeFolder(path);
        if (!removed.ok) {
          setError(removed.error);
          return;
        }
        finishedRef.current();
      } finally {
        runningRef.current = false;
        setIsRunning(false);
      }
    },
    [service],
  );

  const cancel = useCallback(async () => {
    const cancelled = await service.cancelImport();
    if (!cancelled.ok) {
      setError(cancelled.error);
    }
  }, [service]);

  const dismiss = useCallback(() => {
    setSummary(null);
    setError(null);
  }, []);

  return {
    isRunning,
    progress,
    summary,
    error,
    importFiles,
    addFolder,
    rescanAll,
    rescanFolder,
    removeFolder,
    cancel,
    dismiss,
  };
}

/** Debounces a value so typing in a search box does not query per keystroke. */
export function useDebouncedValue<T>(value: T, delayMs = 200): T {
  const [debounced, setDebounced] = useState(value);

  useEffect(() => {
    const timer = setTimeout(() => {
      setDebounced(value);
    }, delayMs);

    return () => {
      clearTimeout(timer);
    };
  }, [value, delayMs]);

  return debounced;
}

export interface FoldersView {
  readonly status: LibraryStatus;
  readonly folders: readonly LibraryFolder[];
  readonly error: SonoError | null;
  readonly refresh: () => void;
}

/** Reads the watched-folder list on its own, for screens outside the library. */
export function useLibraryFolders(service: LibraryService = desktopLibrary): FoldersView {
  const [status, setStatus] = useState<LibraryStatus>('loading');
  const [folders, setFolders] = useState<readonly LibraryFolder[]>([]);
  const [error, setError] = useState<SonoError | null>(null);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    let cancelled = false;

    void service.listFolders().then((result) => {
      if (cancelled) {
        return;
      }
      if (!result.ok) {
        setError(result.error);
        setStatus('error');
        return;
      }
      setError(null);
      setFolders(result.value);
      setStatus('ready');
    });

    return () => {
      cancelled = true;
    };
  }, [service, reloadToken]);

  const refresh = useCallback(() => {
    setReloadToken((token) => token + 1);
  }, []);

  return { status, folders, error, refresh };
}
