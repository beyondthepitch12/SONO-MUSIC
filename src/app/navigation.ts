/**
 * Navigation model for the desktop shell.
 *
 * Sections map 1:1 to feature modules. Routing is a plain state switch for now:
 * a router is only worth adding when deep links and history exist.
 */

import type { IconName } from '@/ui/components/Icon';

export type SectionId = 'library' | 'playlists' | 'downloads' | 'search' | 'settings' | 'diagnostics';

export interface SectionDefinition {
  readonly id: SectionId;
  readonly label: string;
  readonly icon: IconName;
  readonly title: string;
  readonly description: string;
}

export const SECTIONS: readonly SectionDefinition[] = [
  {
    id: 'library',
    label: 'Library',
    icon: 'library',
    title: 'Library',
    description: 'Music stored on this device.',
  },
  {
    id: 'playlists',
    label: 'Playlists',
    icon: 'playlist',
    title: 'Playlists',
    description: 'Collections you build yourself. Not available yet.',
  },
  {
    id: 'downloads',
    label: 'Downloads',
    icon: 'download',
    title: 'Downloads',
    description: 'Music kept on this device for offline listening. Not available yet.',
  },
  {
    id: 'search',
    label: 'Search',
    icon: 'search',
    title: 'Search',
    description: 'Search the music stored on this device.',
  },
  {
    id: 'settings',
    label: 'Settings',
    icon: 'settings',
    title: 'Settings',
    description: 'Preferences, storage, and privacy.',
  },
  {
    id: 'diagnostics',
    label: 'Diagnostics',
    icon: 'diagnostics',
    title: 'Diagnostics',
    description: 'Runtime and storage information reported by this device.',
  },
];

const SECTIONS_BY_ID = new Map<SectionId, SectionDefinition>(SECTIONS.map((section) => [section.id, section]));

export function getSection(id: SectionId): SectionDefinition {
  const section = SECTIONS_BY_ID.get(id);
  if (!section) {
    throw new Error(`Unknown section: ${id}`);
  }
  return section;
}
