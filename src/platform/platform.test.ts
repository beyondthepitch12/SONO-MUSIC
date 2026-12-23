import { describe, expect, it } from 'vitest';

import { SonoError } from '@/core/errors';
import { isDesktopRuntime, parseRuntimeInfo } from '@/platform';

const validPayload = {
  appVersion: '0.1.0',
  tauriVersion: '2.13.1',
  platform: 'windows',
  databasePath: 'C:/Users/example/AppData/Roaming/app.sono.music/sono.sqlite3',
  databaseReady: true,
  schemaVersion: 1,
  databaseError: null,
};

describe('parseRuntimeInfo', () => {
  it('accepts a complete payload from the Rust backend', () => {
    expect(parseRuntimeInfo(validPayload)).toEqual(validPayload);
  });

  it('maps unknown platforms to "unknown" instead of guessing', () => {
    expect(parseRuntimeInfo({ ...validPayload, platform: 'plan9' }).platform).toBe('unknown');
  });

  it('normalises a missing database error to null', () => {
    const { databaseError: _databaseError, ...withoutError } = validPayload;
    expect(parseRuntimeInfo(withoutError).databaseError).toBeNull();
  });

  it('rejects payloads that are missing required fields', () => {
    expect(() => parseRuntimeInfo(null)).toThrow(SonoError);
    expect(() => parseRuntimeInfo({ appVersion: '0.1.0' })).toThrow(/incomplete/);
    expect(() => parseRuntimeInfo({ ...validPayload, schemaVersion: '1' })).toThrow(/incomplete/);
  });
});

describe('isDesktopRuntime', () => {
  it('is false when the Tauri bridge is absent', () => {
    expect(isDesktopRuntime()).toBe(false);
  });
});
