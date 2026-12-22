/**
 * Download contract.
 *
 * Contract only, and deliberately conservative: SONO downloads only content the
 * user is entitled to obtain, through provider adapters that expose an authorised
 * download method. SONO never bypasses DRM, paywalls, or access controls, and it
 * never fakes progress for a download that is not running.
 */

import type { DownloadId, ProviderId, TrackId } from '@/core/ids';
import type { Result } from '@/core/result';
import type { SonoError } from '@/core/errors';

export type DownloadStatus = 'queued' | 'running' | 'paused' | 'completed' | 'failed' | 'cancelled';

export interface DownloadTask {
  readonly id: DownloadId;
  readonly trackId: TrackId;
  readonly providerId: ProviderId;
  readonly status: DownloadStatus;
  /** Bytes transferred so far, or `null` while the size is unknown. */
  readonly bytesReceived: number | null;
  readonly bytesTotal: number | null;
  readonly errorMessage: string | null;
  readonly createdAt: number;
  readonly completedAt: number | null;
}

export interface DownloadRequest {
  readonly trackId: TrackId;
  readonly providerId: ProviderId;
}

export interface DownloadService {
  listTasks(): Promise<Result<readonly DownloadTask[], SonoError>>;
  enqueue(request: DownloadRequest): Promise<Result<DownloadTask, SonoError>>;
  pause(id: DownloadId): Promise<Result<void, SonoError>>;
  resume(id: DownloadId): Promise<Result<void, SonoError>>;
  cancel(id: DownloadId): Promise<Result<void, SonoError>>;
  remove(id: DownloadId): Promise<Result<void, SonoError>>;
}
