/**
 * Music library domain models.
 *
 * These mirror the DTOs in `src-tauri/src/models.rs`. Optional fields are `null`
 * when the file genuinely lacks the information: the UI describes that honestly
 * instead of inventing an artist, album, or duration.
 */

import type { TrackId } from '@/core/ids';
import type { Result } from '@/core/result';
import type { SonoError } from '@/core/errors';

export type TrackSortField = 'title' | 'artist' | 'album' | 'addedAt' | 'duration';
export type SortDirection = 'asc' | 'desc';

export interface Track {
  readonly id: TrackId;
  readonly title: string;
  readonly artistName: string | null;
  readonly albumTitle: string | null;
  readonly albumArtist: string | null;
  readonly durationMs: number | null;
  readonly trackNumber: number | null;
  readonly discNumber: number | null;
  readonly genre: string | null;
  readonly releaseYear: number | null;
  /** Container as it appears in the file extension, e.g. `MP3` or `FLAC`. */
  readonly format: string | null;
  readonly bitrateKbps: number | null;
  readonly sampleRateHz: number | null;
  /** Absolute path on this device. Never a remote URL. */
  readonly filePath: string;
  readonly artworkMime: string | null;
  readonly hasArtwork: boolean;
  readonly isMissing: boolean;
  readonly addedAt: number;
}

export interface TrackPage {
  readonly tracks: readonly Track[];
  readonly total: number;
}

export interface Album {
  readonly title: string | null;
  readonly artistName: string | null;
  readonly trackCount: number;
  readonly year: number | null;
  readonly artworkTrackId: TrackId | null;
  readonly hasArtwork: boolean;
  readonly artworkMime: string | null;
}

export interface Artist {
  readonly name: string | null;
  readonly trackCount: number;
  readonly albumCount: number;
}

export interface LibraryFolder {
  readonly path: string;
  readonly addedAt: number;
  readonly lastScannedAt: number | null;
  readonly isMissing: boolean;
  readonly trackCount: number;
}

export interface TrackQuery {
  readonly search?: string;
  readonly sortBy?: TrackSortField;
  readonly direction?: SortDirection;
  readonly limit?: number;
  readonly offset?: number;
}

export interface SearchQuery {
  readonly search?: string;
  readonly limit?: number;
}

export interface ImportFailure {
  readonly path: string;
  readonly reason: string;
}

export type ImportPhase = 'scanning' | 'importing' | 'finishing';

export interface ImportProgress {
  readonly phase: ImportPhase;
  readonly processed: number;
  readonly total: number;
  readonly imported: number;
  readonly updated: number;
  readonly skipped: number;
  readonly failed: number;
  readonly currentFile: string | null;
}

export interface ImportSummary {
  readonly discovered: number;
  readonly imported: number;
  readonly updated: number;
  readonly skipped: number;
  readonly failed: number;
  /** Files in a scanned folder that are not audio SONO imports. */
  readonly ignored: number;
  readonly cancelled: boolean;
  /**
   * Folders whose traversal failed or was interrupted. Their missing-file markers
   * were left untouched, so some tracks may still look present after a failed walk.
   */
  readonly incompleteScans: number;
  readonly failures: readonly ImportFailure[];
}

/**
 * The contract the UI depends on. The desktop implementation lives in
 * `@/platform/library`; the browser preview reports it as unavailable.
 */
export interface LibraryService {
  listTracks(query?: TrackQuery): Promise<Result<TrackPage, SonoError>>;
  listAlbums(query?: SearchQuery): Promise<Result<readonly Album[], SonoError>>;
  listArtists(query?: SearchQuery): Promise<Result<readonly Artist[], SonoError>>;
  listFolders(): Promise<Result<readonly LibraryFolder[], SonoError>>;
  addFolder(path: string): Promise<Result<LibraryFolder, SonoError>>;
  removeFolder(path: string): Promise<Result<boolean, SonoError>>;
  importPaths(paths: readonly string[]): Promise<Result<ImportSummary, SonoError>>;
  rescanFolder(path: string): Promise<Result<ImportSummary, SonoError>>;
  rescanAll(): Promise<Result<ImportSummary, SonoError>>;
  cancelImport(): Promise<Result<boolean, SonoError>>;
  readArtwork(trackId: TrackId): Promise<Result<ArrayBuffer, SonoError>>;
  supportedFormats(): Promise<Result<readonly string[], SonoError>>;
  onImportProgress(listener: (progress: ImportProgress) => void): () => void;
}
