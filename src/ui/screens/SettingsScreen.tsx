import { OFFLINE_ACCOUNT_STATE } from '@/accounts';
import { useLibraryFolders } from '@/library/hooks';
import { DEFAULT_PREFERENCES } from '@/preferences';

/**
 * Settings shows the real default preference values the shell runs with, plus
 * the folders the library actually stores. Editing arrives in Milestone 6, so
 * nothing here pretends to save.
 */
export function SettingsScreen() {
  const preferences = DEFAULT_PREFERENCES;
  const folderState = useLibraryFolders();

  const label = (value: string) => value.charAt(0).toUpperCase() + value.slice(1);

  const foldersState = (() => {
    if (folderState.status === 'loading') {
      return 'Reading…';
    }
    if (folderState.status === 'error') {
      return 'Unavailable in this environment';
    }
    if (folderState.folders.length === 0) {
      return 'None added';
    }
    return folderState.folders.map((folder) => folder.path).join(', ');
  })();

  return (
    <div>
      <section className="sono-section">
        <h2 className="sono-section__title">Appearance</h2>
        <div className="sono-data-list">
          <div className="sono-data-list__row">
            <span className="sono-data-list__label">Theme</span>
            <span className="sono-data-list__value">SONO Dark</span>
          </div>
          <div className="sono-data-list__row">
            <span className="sono-data-list__label">Startup section</span>
            <span className="sono-data-list__value">{label(preferences.startupSection)}</span>
          </div>
        </div>
      </section>

      <section className="sono-section">
        <h2 className="sono-section__title">Playback</h2>
        <div className="sono-data-list">
          <div className="sono-data-list__row">
            <span className="sono-data-list__label">Crossfade</span>
            <span className="sono-data-list__value">
              {preferences.playback.crossfadeMs === 0 ? 'Off' : `${preferences.playback.crossfadeMs} ms`}
            </span>
          </div>
          <div className="sono-data-list__row">
            <span className="sono-data-list__label">Repeat</span>
            <span className="sono-data-list__value">{label(preferences.playback.repeat)}</span>
          </div>
          <div className="sono-data-list__row">
            <span className="sono-data-list__label">Shuffle</span>
            <span className="sono-data-list__value">{preferences.playback.shuffle ? 'On' : 'Off'}</span>
          </div>
        </div>
      </section>

      <section className="sono-section">
        <h2 className="sono-section__title">Library</h2>
        <div className="sono-data-list">
          <div className="sono-data-list__row">
            <span className="sono-data-list__label">Music folders</span>
            <span className="sono-data-list__value sono-data-list__value--muted">
              {foldersState}
            </span>
          </div>
          <div className="sono-data-list__row">
            <span className="sono-data-list__label">Watch for changes</span>
            <span className="sono-data-list__value">
              {preferences.library.watchForChanges ? 'On' : 'Off'}
            </span>
          </div>
        </div>
      </section>

      <section className="sono-section">
        <h2 className="sono-section__title">Account and privacy</h2>
        <div className="sono-data-list">
          <div className="sono-data-list__row">
            <span className="sono-data-list__label">Account</span>
            <span className="sono-data-list__value">Not signed in</span>
          </div>
          <div className="sono-data-list__row">
            <span className="sono-data-list__label">Synchronisation</span>
            <span className="sono-data-list__value">{label(OFFLINE_ACCOUNT_STATE.status)}</span>
          </div>
          <div className="sono-data-list__row">
            <span className="sono-data-list__label">Analytics and tracking</span>
            <span className="sono-data-list__value">None</span>
          </div>
          <div className="sono-data-list__row">
            <span className="sono-data-list__label">Diagnostic logs</span>
            <span className="sono-data-list__value">
              {preferences.storeDiagnosticLogs ? 'Local only' : 'Disabled'}
            </span>
          </div>
        </div>
      </section>

      <p className="sono-note">
        Preferences are read-only in this milestone. Editing and persistence arrive in Milestone 6. Folders are
        scanned when you add them or press Rescan; watching folders automatically is not implemented yet. SONO
        requires no account and collects no analytics.
      </p>
    </div>
  );
}
