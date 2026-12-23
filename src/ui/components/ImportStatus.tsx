/**
 * Import feedback.
 *
 * Progress is rendered from events the Rust importer actually emits. The summary
 * reports the counts returned by the import run, including failures with the
 * reason the file could not be read.
 */

import type { SonoError } from '@/core/errors';
import type { ImportProgress, ImportSummary } from '@/library';
import { shortenPath } from '@/library/format';
import './ImportStatus.css';

export interface ImportStatusProps {
  readonly isRunning: boolean;
  readonly progress: ImportProgress | null;
  readonly summary: ImportSummary | null;
  readonly error: SonoError | null;
  readonly onCancel: () => void;
  readonly onDismiss: () => void;
}

const PHASE_LABEL: Record<ImportProgress['phase'], string> = {
  scanning: 'Scanning folders',
  importing: 'Reading metadata',
  finishing: 'Finishing up',
};

function countLine(progress: ImportProgress): string {
  const parts = [
    `${progress.imported} imported`,
    `${progress.updated} updated`,
    `${progress.skipped} unchanged`,
  ];
  if (progress.failed > 0) {
    parts.push(`${progress.failed} failed`);
  }
  return parts.join(' · ');
}

export function ImportStatus({
  isRunning,
  progress,
  summary,
  error,
  onCancel,
  onDismiss,
}: ImportStatusProps) {
  if (error !== null) {
    return (
      <div className="sono-alert" role="alert">
        <p className="sono-alert__title">The library operation failed</p>
        <p className="sono-alert__body">{error.message}</p>
        <div className="sono-alert__actions">
          <button type="button" className="sono-button sono-button--small" onClick={onDismiss}>
            Dismiss
          </button>
        </div>
      </div>
    );
  }

  if (progress !== null) {
    const percent =
      progress.total > 0 ? Math.min(100, Math.round((progress.processed / progress.total) * 100)) : 0;

    return (
      <section className="sono-import" aria-live="polite">
        <div className="sono-import__header">
          <p className="sono-import__title">
            {PHASE_LABEL[progress.phase]}
            <span className="sono-import__count">
              {progress.processed} / {progress.total}
            </span>
          </p>
          <button
            type="button"
            className="sono-button sono-button--small sono-button--ghost"
            onClick={onCancel}
            disabled={!isRunning}
          >
            Cancel
          </button>
        </div>
        <div
          className="sono-progress"
          role="progressbar"
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={percent}
        >
          <div className="sono-progress__bar" style={{ width: `${percent}%` }} />
        </div>
        <p className="sono-import__line">{countLine(progress)}</p>
        {progress.currentFile !== null ? (
          <p className="sono-import__file">{shortenPath(progress.currentFile, 72)}</p>
        ) : null}
      </section>
    );
  }

  if (summary !== null) {
    const headline = summary.cancelled
      ? 'Import cancelled'
      : summary.discovered === 0
        ? 'Nothing new to import'
        : 'Import finished';

    return (
      <section className="sono-import" aria-live="polite">
        <div className="sono-import__header">
          <p className="sono-import__title">{headline}</p>
          <button
            type="button"
            className="sono-button sono-button--small sono-button--ghost"
            onClick={onDismiss}
          >
            Dismiss
          </button>
        </div>
        <p className="sono-import__line">
          {summary.discovered} files read · {summary.imported} imported · {summary.updated} updated ·{' '}
          {summary.skipped} unchanged
          {summary.failed > 0 ? ` · ${summary.failed} failed` : ''}
        </p>
        {summary.incompleteScans > 0 ? (
          <p className="sono-import__note sono-import__note--warning">
            {summary.incompleteScans === 1
              ? '1 folder could not be read completely'
              : `${summary.incompleteScans} folders could not be read completely`}
            . Missing files were not updated for {summary.incompleteScans === 1 ? 'it' : 'them'}.
          </p>
        ) : null}
        {summary.ignored > 0 ? (
          <p className="sono-import__note">
            {summary.ignored} non-audio {summary.ignored === 1 ? 'file was' : 'files were'} skipped.
          </p>
        ) : null}
        {summary.failures.length > 0 ? (
          <details className="sono-import__failures">
            <summary>
              {summary.failed > summary.failures.length
                ? `Showing ${summary.failures.length} of ${summary.failed} failures`
                : `${summary.failed} ${summary.failed === 1 ? 'failure' : 'failures'}`}
            </summary>
            <ul>
              {summary.failures.map((failure) => (
                <li key={failure.path} className="sono-import__failure">
                  <span className="sono-import__failure-path">{failure.path}</span>
                  <span className="sono-import__failure-reason">{failure.reason}</span>
                </li>
              ))}
            </ul>
          </details>
        ) : null}
      </section>
    );
  }

  return null;
}
