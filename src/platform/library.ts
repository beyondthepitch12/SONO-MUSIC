import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

import { SonoError } from '@/core/errors';
import { err, ok, type Result } from '@/core/result';
import type { TrackId } from '@/core/ids';
import type {
  Album,
  Artist,
  ImportProgress,
  ImportSummary,
  LibraryFolder,
  LibraryService,
  SearchQuery,
  TrackPage,
  TrackQuery,
} from '@/library';
import {
  parseAlbum,
  parseArtist,
  parseImportProgress,
  parseImportSummary,
  parseIpcError,
  parseLibraryFolder,
  parseTrackPage,
} from '@/library/parse';

import { requireDesktop } from './runtime';

/**
 * Desktop implementation of the library contract.
 *
 * Every payload is validated on the way back, so a backend change cannot leak
 * `undefined` into the UI. In a browser preview each call reports that the
 * desktop shell is required instead of pretending the library is empty.
 */

/** Event emitted by the Rust importer while a scan runs. */
export const IMPORT_PROGRESS_EVENT = 'sono://import-progress';

/** Runs a command and converts failures into a `Result`. */
async function run<T>(
  action: string,
  operation: () => Promise<T>,
): Promise<Result<T, SonoError>> {
  try {
    requireDesktop(action);
    return ok(await operation());
  } catch (cause) {
    return err(parseIpcError(cause));
  }
}

function asList<T>(payload: unknown, parseEntry: (value: unknown) => T, label: string): readonly T[] {
  if (!Array.isArray(payload)) {
    throw new SonoError(
      'platform-unavailable',
      `The SONO backend returned an unexpected ${label} list.`,
    );
  }
  return payload.map(parseEntry);
}

async function listTracks(query: TrackQuery = {}): Promise<Result<TrackPage, SonoError>> {
  return run('read the local library', async () =>
    parseTrackPage(await invoke<unknown>('library_list_tracks', { query })),
  );
}

async function listAlbums(query: SearchQuery = {}): Promise<Result<readonly Album[], SonoError>> {
  return run('read the local library', async () =>
    asList(await invoke<unknown>('library_list_albums', { query }), parseAlbum, 'album'),
  );
}

async function listArtists(query: SearchQuery = {}): Promise<Result<readonly Artist[], SonoError>> {
  return run('read the local library', async () =>
    asList(await invoke<unknown>('library_list_artists', { query }), parseArtist, 'artist'),
  );
}

async function listFolders(): Promise<Result<readonly LibraryFolder[], SonoError>> {
  return run('read the local library', async () =>
    asList(await invoke<unknown>('library_list_folders'), parseLibraryFolder, 'folder'),
  );
}

async function addFolder(path: string): Promise<Result<LibraryFolder, SonoError>> {
  return run('add a music folder', async () =>
    parseLibraryFolder(await invoke<unknown>('library_add_folder', { path })),
  );
}

async function removeFolder(path: string): Promise<Result<boolean, SonoError>> {
  return run('remove a music folder', async () => {
    const removed = await invoke<unknown>('library_remove_folder', { path });
    return removed === true;
  });
}

async function importPaths(paths: readonly string[]): Promise<Result<ImportSummary, SonoError>> {
  return run('import music', async () =>
    parseImportSummary(await invoke<unknown>('library_import_paths', { paths: [...paths] })),
  );
}

async function rescanFolder(path: string): Promise<Result<ImportSummary, SonoError>> {
  return run('rescan a music folder', async () =>
    parseImportSummary(await invoke<unknown>('library_rescan_folder', { path })),
  );
}

async function rescanAll(): Promise<Result<ImportSummary, SonoError>> {
  return run('rescan the library', async () =>
    parseImportSummary(await invoke<unknown>('library_rescan_all')),
  );
}

async function cancelImport(): Promise<Result<boolean, SonoError>> {
  return run('cancel the import', async () => {
    const cancelled = await invoke<unknown>('library_cancel_import');
    return cancelled === true;
  });
}

async function supportedFormats(): Promise<Result<readonly string[], SonoError>> {
  return run('read supported formats', async () =>
    asList(
      await invoke<unknown>('library_supported_formats'),
      (value): string => {
        if (typeof value !== 'string') {
          throw new SonoError('platform-unavailable', 'The SONO backend returned an unexpected format list.');
        }
        return value;
      },
      'format',
    ),
  );
}

async function readArtwork(trackId: TrackId): Promise<Result<ArrayBuffer, SonoError>> {
  return run('read embedded artwork', async () =>
    toArrayBuffer(await invoke<unknown>('library_read_artwork', { trackId })),
  );
}

/** Raw command responses arrive as `ArrayBuffer`; tolerate byte arrays too. */
function toArrayBuffer(payload: unknown): ArrayBuffer {
  if (payload instanceof ArrayBuffer) {
    return payload;
  }
  if (ArrayBuffer.isView(payload)) {
    const view = payload as ArrayBufferView;
    return view.buffer.slice(view.byteOffset, view.byteOffset + view.byteLength) as ArrayBuffer;
  }
  if (Array.isArray(payload) && payload.every((byte) => typeof byte === 'number')) {
    return new Uint8Array(payload as number[]).buffer;
  }
  throw new SonoError('artwork-not-found', 'The artwork payload could not be read.');
}

/** Subscribes to import progress events; returns an unsubscribe function. */
function onImportProgress(listener: (progress: ImportProgress) => void): () => void {
  try {
    requireDesktop('follow import progress');
  } catch {
    return () => {};
  }

  let disposed = false;
  let unlisten: (() => void) | null = null;

  void listen<unknown>(IMPORT_PROGRESS_EVENT, (event) => {
    try {
      listener(parseImportProgress(event.payload));
    } catch {
      // A malformed progress event is not worth interrupting an import for.
    }
  })
    .then((stop) => {
      if (disposed) {
        stop();
        return;
      }
      unlisten = stop;
    })
    .catch(() => {
      // Without the event bridge the UI still shows the final summary.
    });

  return () => {
    disposed = true;
    unlisten?.();
  };
}

export const desktopLibrary: LibraryService = {
  addFolder,
  cancelImport,
  importPaths,
  listAlbums,
  listArtists,
  listFolders,
  listTracks,
  onImportProgress,
  readArtwork,
  removeFolder,
  rescanAll,
  rescanFolder,
  supportedFormats,
};
