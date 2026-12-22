/**
 * Lyrics contract.
 *
 * Contract only. Every lyrics document must carry its source so the UI can
 * attribute it. SONO never invents lyrics or timings.
 */

import type { TrackId } from '@/core/ids';
import type { Result } from '@/core/result';
import type { SonoError } from '@/core/errors';

export interface LyricsLine {
  /** `null` when the lyrics are unsynced plain text. */
  readonly startMs: number | null;
  readonly text: string;
}

export type LyricsSourceKind = 'embedded' | 'sidecar-file' | 'provider';

export interface LyricsDocument {
  readonly trackId: TrackId;
  readonly source: LyricsSourceKind;
  /** Human-readable attribution, e.g. a file name or provider name. */
  readonly attribution: string;
  readonly synced: boolean;
  readonly lines: readonly LyricsLine[];
}

export interface LyricsService {
  getLyrics(trackId: TrackId): Promise<Result<LyricsDocument | null, SonoError>>;
}
