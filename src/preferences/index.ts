/**
 * User preferences.
 *
 * `DEFAULT_PREFERENCES` is a real, working default set that the shell reads.
 * Persistence arrives with the storage milestone; nothing here is telemetry.
 */

import type { RepeatMode } from '@/playback';
import type { Result } from '@/core/result';
import type { SonoError } from '@/core/errors';

export type ThemeId = 'sono-dark';

export type StartupSection = 'library' | 'playlists' | 'downloads' | 'search';

export interface PlaybackPreferences {
  readonly volume: number;
  readonly repeat: RepeatMode;
  readonly shuffle: boolean;
  /** Crossfade stays off until a real audio engine can honour it. */
  readonly crossfadeMs: number;
}

export interface LibraryPreferences {
  readonly folders: readonly string[];
  readonly watchForChanges: boolean;
}

export interface UserPreferences {
  readonly theme: ThemeId;
  readonly startupSection: StartupSection;
  readonly playback: PlaybackPreferences;
  readonly library: LibraryPreferences;
  /** Diagnostics are local-only. There is no remote telemetry setting to opt into. */
  readonly storeDiagnosticLogs: boolean;
}

export const DEFAULT_PREFERENCES: UserPreferences = {
  theme: 'sono-dark',
  startupSection: 'library',
  playback: {
    volume: 1,
    repeat: 'off',
    shuffle: false,
    crossfadeMs: 0,
  },
  library: {
    folders: [],
    watchForChanges: false,
  },
  storeDiagnosticLogs: true,
};

export interface PreferencesService {
  get(): Promise<Result<UserPreferences, SonoError>>;
  update(patch: Partial<UserPreferences>): Promise<Result<UserPreferences, SonoError>>;
  subscribe(listener: (preferences: UserPreferences) => void): () => void;
}
