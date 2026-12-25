import type { ReactNode } from 'react';

import type { SectionDefinition, SectionId } from '@/app/navigation';
import { usePlaybackShortcuts } from '@/playback/shortcuts';

import { NowPlayingPanel } from './NowPlayingPanel';
import { PlayerBar } from './PlayerBar';
import { Sidebar } from './Sidebar';
import './AppShell.css';

export interface AppShellProps {
  readonly section: SectionDefinition;
  readonly onSelectSection: (section: SectionId) => void;
  readonly isPanelOpen: boolean;
  readonly onTogglePanel: () => void;
  readonly onClosePanel: () => void;
  readonly children: ReactNode;
}

/**
 * Desktop layout: sidebar, main content, optional right panel, persistent player.
 * The grid is defined in CSS so the panel can open and close without reflow bugs.
 */
export function AppShell({
  section,
  onSelectSection,
  isPanelOpen,
  onTogglePanel,
  onClosePanel,
  children,
}: AppShellProps) {
  usePlaybackShortcuts();

  return (
    <div className="sono-shell" data-panel={isPanelOpen ? 'open' : 'closed'}>
      <Sidebar activeSection={section.id} onSelect={onSelectSection} />

      <main className="sono-main">
        <header className="sono-main__header">
          <p className="sono-main__eyebrow">SONO</p>
          <h1 className="sono-main__title">{section.title}</h1>
          <p className="sono-main__description">{section.description}</p>
        </header>
        <div className="sono-main__body">{children}</div>
      </main>

      {isPanelOpen ? <NowPlayingPanel onClose={onClosePanel} /> : null}

      <PlayerBar isPanelOpen={isPanelOpen} onTogglePanel={onTogglePanel} />
    </div>
  );
}
