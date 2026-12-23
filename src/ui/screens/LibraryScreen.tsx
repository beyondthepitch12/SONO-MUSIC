import { EmptyState } from '@/ui/components/EmptyState';

export function LibraryScreen() {
  return (
    <EmptyState
      description="SONO has not indexed any music on this device yet. Folder scanning, metadata reading, and SQLite storage arrive in Milestone 2."
      note="Milestone 2 — local library"
      title="Your library is empty"
    />
  );
}
