/**
 * Folder list.
 *
 * Shows the folders SONO remembers between launches. Removing a folder stops
 * future scans; it never deletes tracks, so the wording says exactly that.
 */

import type { LibraryFolder } from '@/library';
import { trackCountLabel } from '@/library/format';
import { formatDateTime } from '@/core/time';
import './FolderList.css';

export interface FolderListProps {
  readonly folders: readonly LibraryFolder[];
  readonly disabled: boolean;
  readonly onRescan: (path: string) => void;
  readonly onRemove: (path: string) => void;
}

export function FolderList({ folders, disabled, onRescan, onRemove }: FolderListProps) {
  return (
    <ul className="sono-folders">
      {folders.map((folder) => (
        <li key={folder.path} className="sono-folders__item">
          <div className="sono-folders__text">
            <span className="sono-folders__path" title={folder.path}>
              {folder.path}
            </span>
            <span className="sono-folders__meta">
              {trackCountLabel(folder.trackCount)}
              {folder.lastScannedAt !== null
                ? ` · scanned ${formatDateTime(folder.lastScannedAt)}`
                : ' · not scanned yet'}
              {folder.isMissing ? ' · folder not found' : ''}
            </span>
          </div>
          <div className="sono-folders__actions">
            <button
              type="button"
              className="sono-button sono-button--small"
              onClick={() => onRescan(folder.path)}
              disabled={disabled || folder.isMissing}
            >
              Rescan
            </button>
            <button
              type="button"
              className="sono-button sono-button--small sono-button--ghost"
              onClick={() => onRemove(folder.path)}
              disabled={disabled}
              title="Stops future scans. Tracks stay in the library."
            >
              Remove
            </button>
          </div>
        </li>
      ))}
    </ul>
  );
}
