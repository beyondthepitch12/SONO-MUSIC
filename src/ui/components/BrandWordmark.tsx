/**
 * SONO wordmark and tagline.
 *
 * Only the typographic part of the identity is rendered here. The official
 * silver wave symbol is a brand asset that has not been supplied yet, so the
 * shell deliberately ships without a stand-in mark. See
 * src/assets/brand/README.md and docs/DESIGN_SYSTEM.md.
 */

import './BrandWordmark.css';

export interface BrandWordmarkProps {
  readonly showTagline?: boolean;
}

export function BrandWordmark({ showTagline = true }: BrandWordmarkProps) {
  return (
    <div className="sono-brand">
      <span className="sono-brand__wordmark">SONO</span>
      {showTagline ? <span className="sono-brand__tagline">YOUR MUSIC. OFFLINE.</span> : null}
    </div>
  );
}
