/**
 * Shared error primitives.
 *
 * Every module in SONO reports expected failures through these types instead of
 * throwing ad-hoc strings, so the UI can render honest messages.
 */

export type SonoErrorCode =
  | 'not-implemented'
  | 'invalid-input'
  | 'storage-unavailable'
  | 'platform-unavailable'
  | 'unsupported-operation'
  | 'import-in-progress'
  | 'artwork-not-found'
  | 'unsupported-file'
  | 'track-not-found'
  | 'track-missing'
  | 'track-unavailable'
  | 'unsupported-format'
  | 'audio-device-unavailable'
  | 'playback-failed'
  | 'seek-failed'
  | 'nothing-playing'
  | 'invalid-queue-index'
  | 'engine-unavailable'
  | 'unknown';

export interface SonoErrorOptions {
  cause?: unknown;
}

export class SonoError extends Error {
  readonly code: SonoErrorCode;

  constructor(code: SonoErrorCode, message: string, options?: SonoErrorOptions) {
    super(message, options);
    this.name = 'SonoError';
    this.code = code;
  }
}

/** Thrown by contracts whose behaviour is deliberately absent in this milestone. */
export class NotImplementedError extends SonoError {
  constructor(feature: string) {
    super('not-implemented', `${feature} is not implemented yet. See docs/ROADMAP.md.`);
    this.name = 'NotImplementedError';
  }
}

export function isSonoError(value: unknown): value is SonoError {
  return value instanceof SonoError;
}

export function toSonoError(value: unknown): SonoError {
  if (isSonoError(value)) {
    return value;
  }
  if (value instanceof Error) {
    return new SonoError('unknown', value.message, { cause: value });
  }
  return new SonoError('unknown', String(value));
}

/** Codes the backend may return in a `{ code, message }` rejection. */
const KNOWN_CODES: readonly SonoErrorCode[] = [
  'invalid-input',
  'storage-unavailable',
  'platform-unavailable',
  'import-in-progress',
  'artwork-not-found',
  'unsupported-file',
  'track-not-found',
  'track-missing',
  'track-unavailable',
  'unsupported-format',
  'audio-device-unavailable',
  'playback-failed',
  'seek-failed',
  'nothing-playing',
  'invalid-queue-index',
  'engine-unavailable',
];

/** Maps a rejected Tauri command into a `SonoError`, keeping the backend's code. */
export function parseIpcError(cause: unknown): SonoError {
  if (typeof cause === 'object' && cause !== null) {
    const record = cause as Record<string, unknown>;
    const code = record['code'];
    const message = record['message'];

    if (typeof message === 'string' && message.length > 0) {
      const mapped = KNOWN_CODES.find((known) => known === code) ?? 'unknown';
      return new SonoError(mapped, message, { cause });
    }
  }

  return toSonoError(cause);
}
