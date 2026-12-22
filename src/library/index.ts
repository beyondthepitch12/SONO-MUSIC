/**
 * Music library domain models and the library service contract.
 *
 * Contract only: no scan, import, or metadata extraction exists yet. The library
 * milestone implements this against the local filesystem and the SQLite tables
 * defined in `src-tauri/src/storage/migrations.rs`.
 */

import type { AlbumId, ArtistId, ProviderId, TrackId } from '@/core/ids';
import type { Result } from '@/core/result';
import type { SonoError } from '@/core/errors';

export interface Artist {
  readonly id: ArtistId;
  readonly name: string;
  readonly sortName: string;
}

export interface Album {
  readonly id: AlbumId;
  readonly title: string;
  readonly artistId: ArtistId | null;
  readonly year: number | null;
  readonly artworkPath: string | null;
}

export interface Track {
  readonly id: TrackId;
  readonly title: string;
  readonly artistName: string;
  readonly albumTitle: string | null;
  readonly albumId: AlbumId | null;
  readonly durationMs: number | null;
  /** Absolute path on the local filesystem. Never a remote URL. */
  readonly filePath: string;
  readonly artworkPath: string | null;
  readonly trackNumber: number | null;
  readonly addedAt: number;
  readonly providerId: ProviderId;
}

export type TrackSortField = 'title' | 'artist' | 'album' | 'addedAt' | 'duration';

export interface TrackQuery {
  readonly search?: string;
  readonly sortBy?: TrackSortField;
  readonly direction?: 'asc' | 'desc';
  readonly limit?: number;
  readonly offset?: number;
}

export interface TrackPage {
  readonly tracks: readonly Track[];
  readonly total: number;
}

export interface ImportRequest {
  /** Folders or files chosen by the user. Read-only until the user confirms. */
  readonly paths: readonly string[];
}

export interface ImportSummary {
  readonly imported: number;
  readonly skipped: number;
  readonly failed: number;
}

export interface LibraryService {
  listTracks(query?: TrackQuery): Promise<Result<TrackPage, SonoError>>;
  getTrack(id: TrackId): Promise<Result<Track | null, SonoError>>;
  listAlbums(): Promise<Result<readonly Album[], SonoError>>;
  listArtists(): Promise<Result<readonly Artist[], SonoError>>;
  /** Adds files to the library. Not implemented in this milestone. */
  importPaths(request: ImportRequest): Promise<Result<ImportSummary, SonoError>>;
}
