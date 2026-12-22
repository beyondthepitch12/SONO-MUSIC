/**
 * Storage layer ports.
 *
 * SQLite lives in the Rust core (`src-tauri/src/storage`), which owns the file,
 * the migrations, and the schema version. The frontend never opens the database
 * directly; it asks the backend for health and, in later milestones, for query
 * results through repositories.
 */

import type { Result } from '@/core/result';
import type { SonoError } from '@/core/errors';

export interface StorageHealth {
  readonly ready: boolean;
  /** Highest applied migration. `0` means the database file is not initialised. */
  readonly schemaVersion: number;
  /** Absolute path of the SQLite file, shown in diagnostics. */
  readonly databasePath: string;
  readonly errorMessage: string | null;
}

export interface StorageGateway {
  health(): Promise<Result<StorageHealth, SonoError>>;
}
