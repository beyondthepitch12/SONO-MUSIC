/**
 * Playlist models and service contract.
 *
 * Contract only. Artwork rules are fixed now because they shape the schema:
 * a playlist may have no artwork, user-provided artwork, or the default
 * SONO-styled appearance. SONO never generates fake cover art.
 */

import type { PlaylistId, TrackId } from '@/core/ids';
import type { Result } from '@/core/result';
import type { SonoError } from '@/core/errors';

export type PlaylistArtwork =
  | { readonly kind: 'none' }
  | { readonly kind: 'custom'; readonly filePath: string }
  | { readonly kind: 'default' };

export interface Playlist {
  readonly id: PlaylistId;
  readonly name: string;
  readonly description: string | null;
  readonly artwork: PlaylistArtwork;
  readonly trackCount: number;
  readonly createdAt: number;
  readonly updatedAt: number;
}

export interface PlaylistEntry {
  readonly trackId: TrackId;
  readonly position: number;
  readonly addedAt: number;
}

export interface PlaylistService {
  listPlaylists(): Promise<Result<readonly Playlist[], SonoError>>;
  getPlaylist(id: PlaylistId): Promise<Result<Playlist | null, SonoError>>;
  listEntries(id: PlaylistId): Promise<Result<readonly PlaylistEntry[], SonoError>>;
  createPlaylist(name: string): Promise<Result<Playlist, SonoError>>;
  renamePlaylist(id: PlaylistId, name: string): Promise<Result<Playlist, SonoError>>;
  deletePlaylist(id: PlaylistId): Promise<Result<void, SonoError>>;
  addTracks(id: PlaylistId, trackIds: readonly TrackId[]): Promise<Result<void, SonoError>>;
  removeTrack(id: PlaylistId, trackId: TrackId): Promise<Result<void, SonoError>>;
  setArtwork(id: PlaylistId, artwork: PlaylistArtwork): Promise<Result<void, SonoError>>;
}
