import { invoke } from '@tauri-apps/api/core';

import { SonoError } from '@/core/errors';
import { err, ok, type Result } from '@/core/result';

/**
 * The only module allowed to touch Tauri APIs directly.
 *
 * Everything platform-specific is isolated here so the browser build (and later
 * Android) can swap or stub the bridge without touching feature code.
 */

export type DesktopPlatform = 'windows' | 'macos' | 'linux' | 'unknown';

export interface DesktopRuntimeInfo {
  readonly appVersion: string;
  readonly tauriVersion: string;
  readonly platform: DesktopPlatform;
  readonly databasePath: string;
  readonly databaseReady: boolean;
  readonly schemaVersion: number;
  /** Set when the backend could not open or migrate the database. */
  readonly databaseError: string | null;
}

export function isDesktopRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

/**
 * Guards operations that only exist in the desktop shell.
 *
 * The browser preview is useful for UI work, but it must say what it cannot do
 * instead of showing an empty library that looks like real data.
 */
export function requireDesktop(action: string): void {
  if (!isDesktopRuntime()) {
    throw new SonoError(
      'platform-unavailable',
      `Launch the SONO desktop shell to ${action}. The browser preview has no local library access.`,
    );
  }
}

function parseDesktopPlatform(value: unknown): DesktopPlatform {
  switch (value) {
    case 'windows':
    case 'macos':
    case 'linux':
      return value;
    default:
      return 'unknown';
  }
}

/** Validates the IPC payload so backend/frontend drift fails loudly and locally. */
export function parseRuntimeInfo(payload: unknown): DesktopRuntimeInfo {
  if (typeof payload !== 'object' || payload === null) {
    throw new SonoError('platform-unavailable', 'The SONO backend returned an invalid runtime payload.');
  }

  const record = payload as Record<string, unknown>;
  const appVersion = record['appVersion'];
  const tauriVersion = record['tauriVersion'];
  const databasePath = record['databasePath'];
  const databaseReady = record['databaseReady'];
  const schemaVersion = record['schemaVersion'];

  if (typeof appVersion !== 'string' || typeof tauriVersion !== 'string' || typeof databasePath !== 'string') {
    throw new SonoError('platform-unavailable', 'The SONO backend returned an incomplete runtime payload.');
  }
  if (typeof databaseReady !== 'boolean' || typeof schemaVersion !== 'number') {
    throw new SonoError('platform-unavailable', 'The SONO backend returned an incomplete storage payload.');
  }

  return {
    appVersion,
    tauriVersion,
    platform: parseDesktopPlatform(record['platform']),
    databasePath,
    databaseReady,
    schemaVersion,
    databaseError: typeof record['databaseError'] === 'string' ? record['databaseError'] : null,
  };
}

export async function readDesktopRuntimeInfo(): Promise<Result<DesktopRuntimeInfo, SonoError>> {
  if (!isDesktopRuntime()) {
    return err(
      new SonoError(
        'platform-unavailable',
        'Running in a browser preview. Launch the desktop shell to read storage diagnostics.',
      ),
    );
  }

  try {
    const payload = await invoke<unknown>('runtime_info');
    return ok(parseRuntimeInfo(payload));
  } catch (cause) {
    if (cause instanceof SonoError) {
      return err(cause);
    }
    return err(new SonoError('platform-unavailable', 'The SONO backend could not report runtime information.', { cause }));
  }
}
