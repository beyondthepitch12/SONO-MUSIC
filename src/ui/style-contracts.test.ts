import { describe, expect, it } from 'vitest';

/**
 * Layout contracts that a DOM-less test runner cannot check by rendering.
 *
 * Two real defects came from these rules, and neither is visible without a
 * layout engine: an artwork size that resolved to a percentage inside the
 * flexible player row grew to 722x722 px in a 93 px bar and pushed the transport
 * out of view, and a table cell with `display: flex` stopped matching the box of
 * its neighbours, so the row band broke at the Length column. The stylesheets and
 * component sources are read as text and asserted directly.
 */

const stylesheets = import.meta.glob('./**/*.css', {
  query: '?raw',
  import: 'default',
  eager: true,
}) as Record<string, string>;

const sources = import.meta.glob('./**/*.tsx', {
  query: '?raw',
  import: 'default',
  eager: true,
}) as Record<string, string>;

function stylesheet(path: string): string {
  const source = stylesheets[path];
  if (source === undefined) {
    throw new Error(`No stylesheet at ${path}`);
  }
  return source;
}

/** The declaration block of the first rule matching `selector`. */
function declarationsFor(css: string, selector: string): string {
  const match = new RegExp(`${selector}\\s*\\{([^}]*)\\}`).exec(css);
  if (match === null || match[1] === undefined) {
    throw new Error(`No rule for ${selector}`);
  }
  return match[1];
}

function widthOf(block: string): string {
  const match = /(?:^|[;\s])width:\s*([^;]+);/.exec(block);
  if (match === null || match[1] === undefined) {
    throw new Error(`No width in ${block}`);
  }
  return match[1].trim();
}

function artworkRule(size: string): string {
  return declarationsFor(
    stylesheet('./components/Artwork.css'),
    `\\.sono-artwork\\[data-size='${size}'\\]`,
  );
}

describe('artwork sizes', () => {
  it.each(['sm', 'md', 'lg'])('keeps %s a fixed box', (size) => {
    expect(widthOf(artworkRule(size))).toMatch(/^\d+(?:\.\d+)?px$/);
  });

  it('lets only the explicit fill size take its parent width', () => {
    expect(widthOf(artworkRule('fill'))).toBe('100%');
  });

  it('defines a rule for every size the components ask for', () => {
    const requested = new Set(
      Object.values(sources)
        .flatMap((source) => [...source.matchAll(/<Artwork\b[^>]*?\bsize="([^"]+)"/g)])
        .map((match) => match[1])
        .filter((size): size is string => size !== undefined),
    );

    expect(requested.size).toBeGreaterThan(2);
    for (const size of requested) {
      expect(() => artworkRule(size)).not.toThrow();
    }
  });
});

describe('track table cells', () => {
  const css = stylesheet('./components/TrackTable.css');
  const component = sources['./components/TrackTable.tsx'] ?? '';

  const cellClasses = new Set(
    [...component.matchAll(/<(?:td|th)\b[^>]*?\bclassName="([^"]+)"/g)].flatMap((match) =>
      (match[1] ?? '').split(/\s+/).filter((name) => name.length > 0),
    ),
  );

  it('finds the cell classes it is checking', () => {
    expect(component).toContain('sono-tracks__row');
    expect(cellClasses.size).toBeGreaterThan(3);
  });

  it.each([...cellClasses])('keeps %s a table cell', (className) => {
    const rules = [
      ...css.matchAll(new RegExp(`\\.${className}(?![\\w-])[^{}]*\\{([^}]*)\\}`, 'g')),
    ];

    for (const rule of rules) {
      expect(rule[1] ?? '').not.toMatch(/display:\s*(?:inline-)?(?:flex|grid)/);
    }
  });
});

/**
 * Player bar wiring.
 *
 * A rule can be right in the module that owns it and still be unused: the volume
 * control spent a release claiming to be available without a track while the
 * markup still disabled it until one was selected. These assertions read the
 * component source so the wiring itself is checked, not just the rule.
 */
describe('player bar wiring', () => {
  const bar = sources['./layout/PlayerBar.tsx'] ?? '';

  it('finds the player bar source', () => {
    expect(bar).toContain('sono-player__volume');
  });

  it('does not disable the volume control until a track is selected', () => {
    expect(bar).not.toContain('disabled={!hasTrack');
    expect(bar).toContain('disabled={!availability.volume}');
  });

  it('sends volume while the pointer is still down', () => {
    expect(bar).toContain('onChange={(event) => dragVolume(');
    expect(bar).toContain('volumeSender.push(');
    // Releasing only flushes what the drag already sent.
    expect(bar).toContain('await volumeSender.flush()');
  });

  it('never disables a control because a command is in flight', () => {
    expect(bar).not.toMatch(/disabled=\{[^}]*pending/);
  });

  it('says when the volume controls the whole machine', () => {
    expect(bar).toContain('volumeLabel(playback.volumeSource)');
    expect(bar).toContain('muteLabel(playback.volumeSource)');
  });
});
