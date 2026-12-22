/**
 * Thin line icons drawn on a 24x24 grid with a 1.25 stroke.
 *
 * These are functional UI glyphs, not brand artwork. The SONO wave symbol is a
 * separate brand asset and is intentionally absent — see docs/DESIGN_SYSTEM.md.
 */

export type IconName =
  | 'library'
  | 'playlist'
  | 'download'
  | 'search'
  | 'settings'
  | 'diagnostics'
  | 'play'
  | 'pause'
  | 'skip-back'
  | 'skip-forward'
  | 'volume'
  | 'panel-right'
  | 'close'
  | 'note';

export interface IconProps {
  readonly name: IconName;
  readonly size?: number;
  readonly className?: string;
}

function IconPaths({ name }: { readonly name: IconName }) {
  switch (name) {
    case 'library':
      return (
        <>
          <path d="M4 6h9M4 12h9M4 18h9" />
          <path d="M17 4v16" />
        </>
      );
    case 'playlist':
      return (
        <>
          <path d="M4 7h12M4 12h12M4 17h8" />
          <path d="M19 11v6" />
        </>
      );
    case 'download':
      return (
        <>
          <path d="M12 4v10" />
          <path d="M8 10l4 4 4-4" />
          <path d="M5 19h14" />
        </>
      );
    case 'search':
      return (
        <>
          <circle cx="11" cy="11" r="6" />
          <path d="M20 20l-4.6-4.6" />
        </>
      );
    case 'settings':
      return (
        <>
          <circle cx="12" cy="12" r="3" />
          <path d="M12 3v2.4M12 18.6V21M3 12h2.4M18.6 12H21M5.6 5.6l1.7 1.7M16.7 16.7l1.7 1.7M18.4 5.6l-1.7 1.7M7.3 16.7l-1.7 1.7" />
        </>
      );
    case 'diagnostics':
      return <path d="M3 12h3l2.4-6 3.6 12 2.4-6H21" />;
    case 'play':
      return <path d="M8 5.5l10.5 6.5L8 18.5z" />;
    case 'pause':
      return <path d="M9 5v14M15 5v14" />;
    case 'skip-back':
      return (
        <>
          <path d="M18 5.5v13L9 12z" />
          <path d="M5.5 5v14" />
        </>
      );
    case 'skip-forward':
      return (
        <>
          <path d="M6 5.5v13L15 12z" />
          <path d="M18.5 5v14" />
        </>
      );
    case 'volume':
      return (
        <>
          <path d="M5 9.5h3L12 6v12l-4-3.5H5z" />
          <path d="M15.5 9.5a3.5 3.5 0 010 5" />
        </>
      );
    case 'panel-right':
      return (
        <>
          <rect x="3.5" y="4.5" width="17" height="15" rx="2" />
          <path d="M15 4.5v15" />
        </>
      );
    case 'close':
      return <path d="M6 6l12 12M18 6L6 18" />;
    case 'note':
      return (
        <>
          <circle cx="8" cy="17" r="2.5" />
          <circle cx="16.5" cy="15" r="2.5" />
          <path d="M10.5 17V6.5l8.5-2V15" />
        </>
      );
  }
}

export function Icon({ name, size = 18, className }: IconProps) {
  return (
    <svg
      aria-hidden="true"
      className={className}
      fill="none"
      height={size}
      stroke="currentColor"
      strokeLinecap="round"
      strokeLinejoin="round"
      strokeWidth={1.25}
      viewBox="0 0 24 24"
      width={size}
    >
      <IconPaths name={name} />
    </svg>
  );
}
