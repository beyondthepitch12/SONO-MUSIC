import { EmptyState } from '@/ui/components/EmptyState';

export function SearchScreen() {
  return (
    <EmptyState
      description="Search will cover your local library first, then providers you have explicitly authorised. It arrives with the library milestone."
      note="Milestone 2 — search"
      title="Search is not available yet"
    />
  );
}
