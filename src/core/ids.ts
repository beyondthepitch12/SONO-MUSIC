/**
 * Branded identifiers.
 *
 * Branding stops accidental mixing of `TrackId` and `PlaylistId` at compile time
 * while keeping plain strings in the database and across the IPC boundary.
 */

declare const brand: unique symbol;

export type Brand<TValue, TBrand extends string> = TValue & { readonly [brand]: TBrand };

export type TrackId = Brand<string, 'TrackId'>;
export type AlbumId = Brand<string, 'AlbumId'>;
export type ArtistId = Brand<string, 'ArtistId'>;
export type PlaylistId = Brand<string, 'PlaylistId'>;
export type DownloadId = Brand<string, 'DownloadId'>;
export type ProviderId = Brand<string, 'ProviderId'>;

function cast<TId extends Brand<string, string>>(value: string): TId {
  return value as TId;
}

export const asTrackId = (value: string): TrackId => cast<TrackId>(value);
export const asAlbumId = (value: string): AlbumId => cast<AlbumId>(value);
export const asArtistId = (value: string): ArtistId => cast<ArtistId>(value);
export const asPlaylistId = (value: string): PlaylistId => cast<PlaylistId>(value);
export const asDownloadId = (value: string): DownloadId => cast<DownloadId>(value);
export const asProviderId = (value: string): ProviderId => cast<ProviderId>(value);

/** Cryptographically random identifier; used for locally created records. */
export function newId(): string {
  return crypto.randomUUID();
}
