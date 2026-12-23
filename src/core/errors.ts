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
