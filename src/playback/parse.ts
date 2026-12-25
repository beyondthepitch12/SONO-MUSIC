/**
 * Validation for playback payloads crossing the IPC boundary.
 *
 * The backend is the only source of playback truth, so a malformed payload is a
 * bug that must fail loudly: a wrong status could make the UI claim it is playing
 * something it is not.
 */

import { SonoError } from '@/core/errors';
import { asTrackId } from '@/core/ids';
import type { PlaybackState, PlaybackStatus, QueueEntry, VolumeSource } from '@/playback';

type Payload = Record<string, unknown>;

const STATUSES: readonly PlaybackStatus[] = ['idle', 'loading', 'playing', 'paused', 'ended', 'error'];
const VOLUME_SOURCES: readonly VolumeSource[] = ['system', 'internal'];

function invalid(label: string, detail: string): never {
  throw new SonoError('platform-unavailable', `The SONO backend returned an invalid ${label}: ${detail}`);
}

function asRecord(value: unknown, label: string): Payload {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) {
    invalid(label, 'expected an object');
  }
  return value as Payload;
}

function asString(record: Payload, key: string, label: string): string {
  const value = record[key];
  if (typeof value !== 'string') {
    invalid(label, `"${key}" must be a string`);
  }
  return value;
}

function asOptionalString(record: Payload, key: string, label: string): string | null {
  const value = record[key];
  if (value === null || value === undefined) {
    return null;
  }
  if (typeof value !== 'string') {
    invalid(label, `"${key}" must be a string or null`);
  }
  return value;
}

function asNumber(record: Payload, key: string, label: string): number {
  const value = record[key];
  if (typeof value !== 'number' || !Number.isFinite(value)) {
    invalid(label, `"${key}" must be a finite number`);
  }
  return value;
}

function asBoolean(record: Payload, key: string, label: string): boolean {
  const value = record[key];
  if (typeof value !== 'boolean') {
    invalid(label, `"${key}" must be a boolean`);
  }
  return value;
}

function parseVolumeSource(value: unknown): VolumeSource {
  const source = VOLUME_SOURCES.find((known) => known === value);
  if (source === undefined) {
    invalid('playback state', `unknown volume source "${String(value)}"`);
  }
  return source;
}

function parseStatus(value: unknown): PlaybackStatus {
  const status = STATUSES.find((known) => known === value);
  if (status === undefined) {
    invalid('playback state', `unknown status "${String(value)}"`);
  }
  return status;
}

export function parseQueueEntry(value: unknown): QueueEntry {
  const record = asRecord(value, 'queue entry');
  return {
    trackId: asTrackId(asString(record, 'trackId', 'queue entry')),
    title: asString(record, 'title', 'queue entry'),
    artistName: asOptionalString(record, 'artistName', 'queue entry'),
    albumTitle: asOptionalString(record, 'albumTitle', 'queue entry'),
    durationMs: record['durationMs'] === null ? null : asNumber(record, 'durationMs', 'queue entry'),
    hasArtwork: asBoolean(record, 'hasArtwork', 'queue entry'),
    artworkMime: asOptionalString(record, 'artworkMime', 'queue entry'),
  };
}

function parseQueue(value: unknown): readonly QueueEntry[] {
  if (!Array.isArray(value)) {
    invalid('playback state', '"queue" must be an array');
  }
  return value.map(parseQueueEntry);
}

function parseQueueIndex(value: unknown, queueLength: number): number | null {
  if (value === null) {
    return null;
  }
  if (typeof value !== 'number' || !Number.isInteger(value) || value < 0) {
    invalid('playback state', '"queueIndex" must be a non-negative integer or null');
  }
  if (value >= queueLength) {
    invalid('playback state', `"queueIndex" ${value} is outside the queue`);
  }
  return value;
}

function parseFailure(value: unknown): PlaybackState['error'] {
  if (value === null) {
    return null;
  }
  const record = asRecord(value, 'playback error');
  return {
    code: asString(record, 'code', 'playback error'),
    message: asString(record, 'message', 'playback error'),
  };
}

export function parsePlaybackState(payload: unknown): PlaybackState {
  const record = asRecord(payload, 'playback state');
  const queue = parseQueue(record['queue']);
  const track = record['track'] === null ? null : parseQueueEntry(record['track']);
  const duration = record['durationMs'];

  return {
    revision: asNumber(record, 'revision', 'playback state'),
    status: parseStatus(record['status']),
    track,
    positionMs: asNumber(record, 'positionMs', 'playback state'),
    durationMs: duration === null ? null : asNumber(record, 'durationMs', 'playback state'),
    volume: asNumber(record, 'volume', 'playback state'),
    muted: asBoolean(record, 'muted', 'playback state'),
    volumeSource: parseVolumeSource(record['volumeSource']),
    queue,
    queueIndex: parseQueueIndex(record['queueIndex'], queue.length),
    error: parseFailure(record['error']),
  };
}
