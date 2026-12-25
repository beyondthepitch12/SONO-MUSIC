# SONO Design System

The identity is deliberately quiet: a near-black canvas, thin silver lines, wide letter spacing, and
type that carries the brand instead of decoration. Every value below exists as a CSS custom property
in `src/theme/tokens.css`. Use tokens; do not hard-code colours, sizes, or timings.

## 1. Brand

### Wordmark

`SONO` set in Montserrat, uppercase, medium weight, wide tracking
(`--sono-tracking-wordmark: 0.42em`). `BrandWordmark` renders the wordmark with the tagline
underneath.

### Tagline

`YOUR MUSIC. OFFLINE.` — uppercase, `--sono-font-size-2xs`, muted text, label tracking
(`--sono-tracking-label`).

### Wave symbol

The silver/white flowing wave symbol is part of the identity but **is not in this repository yet**.
Rules until it arrives:

- Do not draw, generate, or approximate a replacement wave.
- Use the wordmark where a mark is needed (`BrandWordmark`, window title, installer name).
- The application icons in `src-tauri/icons/` are neutral placeholders built from the wordmark plus a
  thin frame. Regenerate them from official artwork with `npx tauri icon <source.png>`.
- Expected asset names are documented in `src/assets/brand/README.md`.
- The name, wordmark, wave symbol, and official icons are all rights reserved and are **not** covered
  by the MIT licence that applies to the code; the terms are in [docs/BRAND.md](BRAND.md).

### Voice

Short, factual, calm. Never claim something is playing, downloaded, or available when it is not. An
empty screen explains what is missing and which milestone delivers it.

## 2. Colour

| Token | Value | Use |
| --- | --- | --- |
| `--sono-color-bg` | `#0B0B0B` | Application background, sidebar, player bar |
| `--sono-color-surface` | `#1E1E1E` | Cards, active navigation item, artwork wells |
| `--sono-color-surface-hover` | `#262626` | Hover state for surfaces and primary controls |
| `--sono-color-text` | `#FFFFFF` | Primary text |
| `--sono-color-text-muted` | `#A0A0A0` | Secondary text, labels, inactive icons |
| `--sono-color-accent` | `#E6E6E6` | Active indicator, progress fill (silver, not a brand hue) |
| `--sono-color-accent-strong` | `#FFFFFF` | Focus ring, pressed/active control tint |
| `--sono-color-border` | `rgba(255,255,255,0.08)` | Dividers and 1px outlines |
| `--sono-color-border-strong` | `rgba(255,255,255,0.16)` | Dashed placeholders, stronger edges |
| `--sono-color-overlay` | `rgba(255,255,255,0.04)` | Subtle hover wash |
| `--sono-color-overlay-hover` | `rgba(255,255,255,0.07)` | Icon button hover |
| `--sono-color-scrim` | `rgba(0,0,0,0.6)` | Reserved for dialogs and overlays |
| `--sono-color-danger` | `#E0604F` | Real errors only (storage failure) |
| `--sono-color-success` | `#7FB08A` | Reserved for confirmed success states; unused today |

Rules:

- There is no brand accent hue. SONO is monochrome; hierarchy comes from value, weight, and spacing.
- `--sono-color-danger` marks genuine failures. Never use it for decoration or emphasis.
- `--sono-color-success` may only describe a state the app has verified.
- No gradients, glows, or coloured shadows.

## 3. Typography

Family: `Montserrat Variable` (self-hosted through `@fontsource-variable/montserrat`, weights
100–900, no runtime network request). Fallback chain:
`'Montserrat Variable', 'Montserrat', 'Segoe UI', system-ui, -apple-system, sans-serif`.

| Token | Value | Use |
| --- | --- | --- |
| `--sono-font-size-2xs` | `0.625rem` (10px) | Eyebrows, labels, taglines, timestamps |
| `--sono-font-size-xs` | `0.6875rem` (11px) | Helper text, data labels |
| `--sono-font-size-sm` | `0.8125rem` (13px) | Navigation, list rows, body |
| `--sono-font-size-md` | `0.9375rem` (15px) | Emphasis, panel track title |
| `--sono-font-size-lg` | `1.125rem` (18px) | Empty state titles |
| `--sono-font-size-xl` | `1.5rem` (24px) | Reserved for large headings |
| `--sono-font-size-2xl` | `2rem` (32px) | Screen titles |

| Token | Value | Use |
| --- | --- | --- |
| `--sono-font-weight-regular` | `400` | Body |
| `--sono-font-weight-medium` | `500` | Titles, active navigation |
| `--sono-font-weight-semibold` | `600` | Reserved for dense data |

| Token | Value | Use |
| --- | --- | --- |
| `--sono-line-height-tight` | `1.2` | Titles |
| `--sono-line-height-normal` | `1.5` | Body |
| `--sono-line-height-relaxed` | `1.65` | Multi-line helper text |

| Token | Value | Use |
| --- | --- | --- |
| `--sono-tracking-wordmark` | `0.42em` | SONO wordmark only |
| `--sono-tracking-label` | `0.16em` | Uppercase labels and eyebrows |
| `--sono-tracking-wide` | `0.08em` | Navigation, titles, buttons |
| `--sono-tracking-normal` | `0.01em` | Body copy |

Rules: uppercase only for labels, eyebrows, and the wordmark. Numeric data (times, counts) uses
`font-variant-numeric: tabular-nums`.

## 4. Spacing, shape, motion

Spacing scale (4px base): `--sono-space-1` 4px, `-2` 8px, `-3` 12px, `-4` 16px, `-5` 24px, `-6` 32px,
`-7` 40px, `-8` 48px, `-9` 64px.

| Token | Value | Use |
| --- | --- | --- |
| `--sono-radius-sm` | `6px` | Rows, small controls |
| `--sono-radius-md` | `10px` | Cards, artwork wells |
| `--sono-radius-lg` | `16px` | Reserved for dialogs |
| `--sono-radius-pill` | `999px` | Icon buttons, progress rail |

Borders are always 1px. There is no separate border-width token.

| Token | Value | Use |
| --- | --- | --- |
| `--sono-duration-fast` | `120ms` | Hover, focus, colour changes |
| `--sono-duration-base` | `200ms` | Panel and layout transitions |
| `--sono-ease-standard` | `cubic-bezier(0.2, 0, 0.2, 1)` | Default easing |

Layout and elevation:

| Token | Value | Use |
| --- | --- | --- |
| `--sono-sidebar-width` | `240px` | Left navigation column |
| `--sono-panel-width` | `320px` | Right now-playing column |
| `--sono-player-height` | `92px` | Persistent bottom player |
| `--sono-control-size` | `32px` | Icon button hit area |
| `--sono-content-max-width` | `1200px` | Reserved for wide content |
| `--sono-shadow-panel` | `0 16px 48px rgba(0,0,0,0.45)` | Reserved for floating surfaces |
| `--sono-z-panel` / `--sono-z-player` | `10` / `20` | Stacking order |

`prefers-reduced-motion: reduce` collapses all transitions and animations to `0.01ms` in `base.css`.

## 5. Icons

- 24×24 viewBox, 1.25px stroke, round caps and joins, `stroke="currentColor"`, no fills.
- Implemented as inline SVG in `src/ui/components/Icon.tsx`; add new glyphs there so the set stays
  thin and consistent.
- Decorative icons are `aria-hidden`; icon-only buttons carry an `aria-label`.
- These are functional UI glyphs, not brand artwork.

## 6. Components

### Navigation item (`.sono-nav-item`)

Height 36px, icon plus label, muted by default, white on hover, white with a 2px left indicator when
`aria-current="page"`. Always a real `<button>`.

### Control button (`.sono-control`)

32px circular icon button; `--primary` is 38px with a surface background. Disabled controls drop to
30% opacity and must carry a `title` explaining why they are unavailable.

### Data list (`.sono-data-list`)

Bordered list of label/value rows used by Settings and Diagnostics. Labels are muted, values are
right-aligned, rows are separated by 1px borders. `--muted` and `--error` modifiers exist for values.

### Empty state (`.sono-empty`)

Title, one-paragraph explanation, and an uppercase note naming the milestone. The note is the honest
signal that the screen is intentionally empty.

### Interaction states

Controls are disabled only when the backend cannot act on them: no track selected, no audio engine, no
next track, unknown duration. A control is never disabled merely because a command is in flight, because
`button:disabled` sets `cursor: not-allowed` and the user then sees the pointer turn into a "not allowed"
symbol mid-click. Repeated commands are dropped by the playback store instead, and the bar says
`Working…` while a request runs.

### Volume and mute reach

The player bar's volume slider and mute button drive the **Windows master volume and mute**, so they change the level of every application on the machine, and the Windows flyout moves SONO's slider in return. The tooltip spells this out (`volumeLabel` / `muteLabel` in `src/playback/controls.ts`). When Core Audio is unavailable SONO falls back to its own gain, the tooltip drops the system claim, and the rest of the bar behaves identically.

The slider sends continuously while the pointer is down: the thumb follows a local draft, the sends are coalesced to one command in flight and always carry the newest value.

### Player bar (`.sono-player`)

Fixed 92px bar: now-playing block on the left, transport plus timeline in the centre, volume and panel
toggle on the right. Every control reflects backend state; with no desktop engine the controls are
disabled and the bar says so instead of pretending to play.

The row height is fixed, so nothing inside it may be sized as a percentage of the row: a fill-width
cover with a square aspect ratio grows to the width of the whole now-playing column and pushes the
transport out of the bar. The cover is a fixed 44px box (`Artwork` size `md`).

### Now playing panel (`.sono-panel`)

320px right-hand column with artwork well, track metadata, queue, and lyrics sections. Opens and
closes from the player bar; the shell grid handles the layout change.

### Brand lockup (`.sono-brand`)

Wordmark above tagline, used in the sidebar header. Do not add a wave glyph until the asset exists.

### Button (`.sono-button`)

Pill outline button, `--sono-font-size-xs`, wide tracking. Variants:

| Variant | Use |
| --- | --- |
| default | Secondary action (`Add folder`, `Rescan`, `Try again`) |
| `--primary` | The one primary action on a screen (`Import music`) |
| `--ghost` | Quiet action in a dense row (`Cancel`, `Remove`, `Asc`) |
| `--small` | Inline actions inside list rows and panels |

Disabled buttons drop to 35% opacity. Every disabled button must make the reason obvious from context
(for example, `Rescan library` is disabled until a folder exists).

### Text field and select (`.sono-field`, `.sono-select`)

The search field is a pill with a leading thin icon; focus is shown by the border, never by a coloured
ring. `input[type="search"]` keeps the native clear affordance. Selects use the same pill geometry and
stay muted until hovered so they do not compete with content.

### Segmented tabs (`.sono-tabs`)

Pill container of uppercase tabs, `aria-selected` drives the active surface. Used for the library views
(Tracks / Albums / Artists / Folders). Tabs change what is displayed in place; they do not navigate.

### Badge (`.sono-badge`)

Small uppercase label for a factual state, currently only `--warning` ("Missing file"). A badge states
what the data says; it is never decoration.

### Alert (`.sono-alert`)

Bordered panel for a real failure: title, the underlying message, and at most two actions. Use
`--sono-color-danger` only here and for destructive warnings.

### Progress (`.sono-progress`)

Three-pixel track with a silver fill and `role="progressbar"`. The width is `processed / total` as
reported by the importer; when the total is unknown the bar stays empty rather than animating.

### Artwork well (`.sono-artwork`)

Square image container. Sizes are fixed: `sm` 34px (table rows), `md` 44px (player bar), `lg` 72px
(now-playing panel), `fill` 100% of a parent that already has a size (album cards). `fill` is the only
percentage size, because inside a flexible row it resolves against the whole row and the square aspect
ratio then makes the cover taller than its container.

Without artwork it shows a surface well with a 35%-opacity note glyph: never generated or stock imagery.
Images load when they scroll into view through a bounded LRU cache of object URLs.

### Track table (`.sono-tracks`)

Columns: index (track number, or an em dash), title with subtitle (album · format), artist, album,
format (5.5rem), length (7rem, right-aligned, tabular figures). Playable rows start playback on click
and offer pause while their track plays. Missing files keep their row with a `Missing file` badge and
muted title.

Cells stay table cells. A `display` override on `td` or `th` takes the element out of the row box, so
its background and border stop lining up with its neighbours and the row band breaks at that column;
flex layout belongs on a wrapper inside the cell.

### Album grid (`.sono-albums`)

Responsive grid of 150px minimum cards: artwork well, album title, artist · track count. Albums are
derived from imported tags; the untagged group is labelled `Unknown album`.

### Artist list (`.sono-artists`)

Bordered rows with a circular initial, the artist name, and `N tracks · N albums`. Untagged tracks are
grouped as `Unknown artist`.

### Folder list (`.sono-folders`)

Remembered music folders with their path, track count, and last scan time, plus `Rescan` and `Remove`
actions. `Remove` only stops future scans; the copy says so explicitly because tracks are kept.

## 7. Playlist artwork states

Playlists support exactly three states, and the database enforces them:

| State | Rendering |
| --- | --- |
| `none` | No artwork. Empty well with a thin dashed border and a muted icon |
| `custom` | User-supplied image, `object-fit: cover`, rounded with `--sono-radius-md` |
| `default` | SONO default appearance: surface fill plus wordmark (or wave once available) |

Never substitute stock photography, generated album art, or another track's artwork.

## 8. Honest content rules for data views

- Unknown metadata renders as `Unknown artist`, `Unknown album`, or `—`. Never guess a value from a
  filename unless the tag is genuinely absent and the fallback is documented (the importer falls back
  to the file name for the *title* only).
- Counts shown in the footer (`6 tracks · 2 folders`) come from the query, not from the rendered rows.
- Empty, loading, and error states are distinct. An error names what failed and offers a retry; an empty
  state explains why it is empty and what to do next.

## 9. Accessibility

- Contrast: `#FFFFFF` on `#0B0B0B` is about 19.7:1; `#A0A0A0` on `#0B0B0B` is about 7.5:1. Both pass
  WCAG AA and AAA for body text.
- Do not push text below roughly 75% opacity: at 65% the muted grey drops to about 3.8:1 and fails AA.
  Opacity is acceptable for decorative elements and disabled controls.
- Focus is visible by default (`:focus-visible` ring in `base.css`); never remove it.
- Every interactive element is a real button or link with an accessible name.
- The shell is keyboard reachable: sidebar → main → player.
