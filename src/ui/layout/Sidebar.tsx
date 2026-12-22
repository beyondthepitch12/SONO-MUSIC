import { SECTIONS, type SectionId } from '@/app/navigation';
import { BrandWordmark } from '@/ui/components/BrandWordmark';
import { Icon } from '@/ui/components/Icon';

import './Sidebar.css';

export interface SidebarProps {
  readonly activeSection: SectionId;
  readonly onSelect: (section: SectionId) => void;
}

export function Sidebar({ activeSection, onSelect }: SidebarProps) {
  return (
    <aside className="sono-sidebar">
      <div className="sono-sidebar__brand">
        <BrandWordmark />
      </div>

      <nav aria-label="Sections" className="sono-sidebar__nav">
        <ul>
          {SECTIONS.map((section) => {
            const isActive = section.id === activeSection;
            return (
              <li key={section.id}>
                <button
                  aria-current={isActive ? 'page' : undefined}
                  className="sono-nav-item"
                  onClick={() => {
                    onSelect(section.id);
                  }}
                  type="button"
                >
                  <Icon name={section.icon} />
                  <span>{section.label}</span>
                </button>
              </li>
            );
          })}
        </ul>
      </nav>

      <div className="sono-sidebar__footer">
        <span className="sono-sidebar__status">
          <span aria-hidden="true" className="sono-sidebar__dot" />
          Local library only
        </span>
        <p className="sono-sidebar__note">No account needed. Nothing is uploaded.</p>
      </div>
    </aside>
  );
}
