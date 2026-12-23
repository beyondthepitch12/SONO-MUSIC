/**
 * Search and discovery contract.
 *
 * Contract only. Local search covers the on-device library; remote search is
 * delegated to provider adapters that must use authorised public APIs. SONO does
 * not scrape services or present unverified metadata as fact.
 */

import type { ProviderId, TrackId } from '@/core/ids';
import type { Result } from '@/core/result';
import type { SonoError } from '@/core/errors';

export type SearchScope = 'library' | 'provider';

export interface SearchResultItem {
  readonly kind: 'track' | 'album' | 'artist' | 'playlist';
  readonly id: string;
  readonly title: string;
  readonly subtitle: string | null;
  readonly artworkPath: string | null;
  /** Set when the item came from a provider rather than the local library. */
  readonly providerId: ProviderId | null;
}

export interface SearchRequest {
  readonly query: string;
  readonly scope: SearchScope;
  readonly providerId?: ProviderId;
  readonly limit?: number;
}

export interface SearchService {
  search(request: SearchRequest): Promise<Result<readonly SearchResultItem[], SonoError>>;
  /** Related content for a track, when the provider supports it. */
  relatedTracks(trackId: TrackId): Promise<Result<readonly SearchResultItem[], SonoError>>;
}
