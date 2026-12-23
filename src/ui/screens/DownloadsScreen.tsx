import { EmptyState } from '@/ui/components/EmptyState';

export function DownloadsScreen() {
  return (
    <EmptyState
      description="Downloads from sources you are entitled to use will appear here, with real progress and real failures. SONO never bypasses DRM, paywalls, or access controls. Download management arrives in Milestone 5."
      note="Milestone 5 — downloads"
      title="Nothing downloaded"
    />
  );
}
