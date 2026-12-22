/**
 * Account and synchronisation contracts.
 *
 * Both are optional by design: SONO is fully usable offline with no account.
 * Contract only — no authentication or sync transport exists yet, and enabling
 * either will be explicit, reversible, and documented before implementation.
 */

import type { Result } from '@/core/result';
import type { SonoError } from '@/core/errors';

export type AuthStatus = 'signed-out' | 'signed-in' | 'unavailable';

export interface AccountProfile {
  readonly id: string;
  readonly displayName: string;
  readonly email: string | null;
}

export interface AccountService {
  getStatus(): AuthStatus;
  getProfile(): Promise<Result<AccountProfile | null, SonoError>>;
  signIn(): Promise<Result<AccountProfile, SonoError>>;
  signOut(): Promise<Result<void, SonoError>>;
}

export type SyncStatus = 'disabled' | 'idle' | 'syncing' | 'error';

export interface SyncState {
  readonly status: SyncStatus;
  readonly lastSyncedAt: number | null;
  readonly errorMessage: string | null;
}

export interface SyncService {
  getState(): SyncState;
  enable(): Promise<Result<void, SonoError>>;
  disable(): Promise<Result<void, SonoError>>;
  syncNow(): Promise<Result<void, SonoError>>;
}

/** The default state of a fresh install: no account, no sync. */
export const OFFLINE_ACCOUNT_STATE: SyncState = {
  status: 'disabled',
  lastSyncedAt: null,
  errorMessage: null,
};
