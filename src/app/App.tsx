import { useEffect, useState } from 'react';

import { getSection, type SectionId } from '@/app/navigation';
import { appLogger } from '@/diagnostics';
import { AppShell } from '@/ui/layout/AppShell';
import { DiagnosticsScreen } from '@/ui/screens/DiagnosticsScreen';
import { DownloadsScreen } from '@/ui/screens/DownloadsScreen';
import { LibraryScreen } from '@/ui/screens/LibraryScreen';
import { PlaylistsScreen } from '@/ui/screens/PlaylistsScreen';
import { SearchScreen } from '@/ui/screens/SearchScreen';
import { SettingsScreen } from '@/ui/screens/SettingsScreen';

function renderScreen(section: SectionId) {
  switch (section) {
    case 'library':
      return <LibraryScreen />;
    case 'playlists':
      return <PlaylistsScreen />;
    case 'downloads':
      return <DownloadsScreen />;
    case 'search':
      return <SearchScreen />;
    case 'settings':
      return <SettingsScreen />;
    case 'diagnostics':
      return <DiagnosticsScreen />;
  }
}

export function App() {
  const [activeSection, setActiveSection] = useState<SectionId>('library');
  const [isPanelOpen, setIsPanelOpen] = useState(false);

  useEffect(() => {
    appLogger.info('Shell ready');
  }, []);

  return (
    <AppShell
      isPanelOpen={isPanelOpen}
      onClosePanel={() => {
        setIsPanelOpen(false);
      }}
      onSelectSection={setActiveSection}
      onTogglePanel={() => {
        setIsPanelOpen((open) => !open);
      }}
      section={getSection(activeSection)}
    >
      {renderScreen(activeSection)}
    </AppShell>
  );
}
