import { useEffect, useState } from 'react';

import type { SonoError } from '@/core/errors';
import type { Result } from '@/core/result';
import { diagnosticsBuffer } from '@/diagnostics';
import { readDesktopRuntimeInfo, type DesktopRuntimeInfo } from '@/platform';

type RuntimeState = Result<DesktopRuntimeInfo, SonoError> | null;

const loadRuntime = () => readDesktopRuntimeInfo();

/**
 * Diagnostics renders only what the backend actually reports. When the Tauri
 * bridge is absent (browser preview) it says so instead of inventing values.
 */
export function DiagnosticsScreen() {
  const [runtime, setRuntime] = useState<RuntimeState>(null);

  useEffect(() => {
    let cancelled = false;

    void loadRuntime().then((result) => {
      if (!cancelled) {
        setRuntime(result);
      }
    });

    return () => {
      cancelled = true;
    };
  }, []);

  const logEntries = diagnosticsBuffer.entries();

  return (
    <div>
      <section className="sono-section">
        <div className="sono-section__heading">
          <h2 className="sono-section__title">Runtime</h2>
          <button
            className="sono-link-button"
            onClick={() => {
              void loadRuntime().then(setRuntime);
            }}
            type="button"
          >
            Refresh
          </button>
        </div>

        {runtime === null ? (
          <p className="sono-note">Reading runtime information…</p>
        ) : runtime.ok ? (
          <div className="sono-data-list">
            <div className="sono-data-list__row">
              <span className="sono-data-list__label">App version</span>
              <span className="sono-data-list__value">{runtime.value.appVersion}</span>
            </div>
            <div className="sono-data-list__row">
              <span className="sono-data-list__label">Tauri</span>
              <span className="sono-data-list__value">{runtime.value.tauriVersion}</span>
            </div>
            <div className="sono-data-list__row">
              <span className="sono-data-list__label">Platform</span>
              <span className="sono-data-list__value">{runtime.value.platform}</span>
            </div>
            <div className="sono-data-list__row">
              <span className="sono-data-list__label">Database schema</span>
              <span className="sono-data-list__value">
                {runtime.value.databaseReady ? `v${String(runtime.value.schemaVersion)}` : 'Not initialised'}
              </span>
            </div>
            <div className="sono-data-list__row">
              <span className="sono-data-list__label">Database file</span>
              <span className="sono-data-list__value sono-data-list__value--muted">{runtime.value.databasePath}</span>
            </div>
            {runtime.value.databaseError === null ? null : (
              <div className="sono-data-list__row">
                <span className="sono-data-list__label">Storage error</span>
                <span className="sono-data-list__value sono-data-list__value--error">
                  {runtime.value.databaseError}
                </span>
              </div>
            )}
          </div>
        ) : (
          <p className="sono-note">{runtime.error.message}</p>
        )}
      </section>

      <section className="sono-section">
        <h2 className="sono-section__title">Recent log entries</h2>
        {logEntries.length === 0 ? (
          <p className="sono-note">No log entries in this session.</p>
        ) : (
          <div className="sono-log">
            {logEntries.map((entry, index) => (
              <div className="sono-log__row" key={`${String(entry.timestamp)}-${String(index)}`}>
                <span>{new Date(entry.timestamp).toLocaleTimeString()}</span>
                <span className="sono-log__level" data-level={entry.level}>
                  {entry.level}
                </span>
                <span>{entry.scope}</span>
                <span className="sono-log__message">{entry.message}</span>
              </div>
            ))}
          </div>
        )}
      </section>

      <p className="sono-note">
        Diagnostic logs stay on this device. SONO has no telemetry and transmits nothing.
      </p>
    </div>
  );
}
