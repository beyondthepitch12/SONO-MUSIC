# SONO — YOUR MUSIC. OFFLINE.

SONO is an open-source, offline-first music application for the music you already own. It plays
local files without an account, without a network connection, and without advertising, tracking, or
data collection.

Repository: `beyondthepitch12/SONO-MUSIC` · Product name: **SONO** · Tagline: **YOUR MUSIC. OFFLINE.**

**Current status: Milestone 2 — local library.** The desktop shell, design tokens, SQLite migration
runner, folder import, tag/metadata reading, artwork extraction, and local search exist. There is no
playback engine, no playlists, and no download support yet. Nothing in the interface pretends
otherwise.

### What works today

- Import individual audio files or a whole folder from the native file picker.
- Read title, artist, album, album artist, track/disc number, genre, year, duration, bitrate, sample
  rate, and embedded cover art from the files themselves.
- Keep the library in SQLite: browser it by track, album, or artist, sort it, page through it, and
  search it locally.
- Remember music folders between launches, rescan them, and mark files that have disappeared as
  missing instead of deleting their records.
- Play local files through a real audio engine: play, pause, seek, volume, mute, next, previous, and a
  queue you can add to, reorder by removing, or clear. Position comes from the audio clock, not a
  timer.
- Control playback from the keyboard: `Space`, `Ctrl + ←/→`, `Ctrl + ↑/↓`, and `Ctrl + M`.
- Share one volume with Windows: on the desktop build the player bar's slider and mute button are the
  Windows master volume and mute, so they stay in step with the tray flyout and the media keys — and they
  therefore change the level of the whole PC. If the system control cannot be opened, SONO falls back to
  its own gain and says so. See `docs/ARCHITECTURE.md`.
- Run fully offline; importing, browsing, searching, and playback never touch the network.

---

## What SONO will be

- A Windows desktop application (first target), then Android, then the browser.
- A player for local files that works with the network cable unplugged.
- A playlist manager with honest artwork states: no artwork, your own artwork, or the default SONO
  appearance.
- A shell for modular music providers that use authorised APIs only.

## What SONO will not do

- No advertising, telemetry, or analytics. No account is required to play your own music.
- No DRM circumvention, paywall bypass, or access-control bypass. Metadata access never implies a
  right to play or download.
- No fabricated songs, fake playlists, invented download progress, or simulated playback. If a
  feature is not implemented, the interface says so.

## Technology

| Layer | Choice | Why |
| --- | --- | --- |
| Desktop shell | Tauri 2 (Rust) | Small binaries, low idle memory, native WebView2 on Windows |
| UI | React 19 + TypeScript | Typed components, strong ecosystem, no runtime surprises |
| Build tool | Vite 8 | Fast dev server and small production bundles |
| Local data | SQLite via `rusqlite` (bundled) | Single-file database, real migrations, no server |
| Styling | Plain CSS with design tokens | No CSS framework weight; tokens keep the identity consistent |
| Audio | rodio 0.23 → cpal (WASAPI) + Symphonia | Pure-Rust decoding, one output stream, seek and position support |
| Tests | Vitest (TypeScript), `cargo test` (Rust) | Fast, dependency-light test runners |

## Requirements

- Node.js 22.12 or newer (24.x recommended) and npm 10+.
- Rust 1.87 or newer with the platform toolchain.
- Windows: Microsoft C++ Build Tools, WebView2 runtime (preinstalled on Windows 10/11), and the
  `x86_64-pc-windows-msvc` Rust toolchain. See [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).
- Linux (development only): `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `librsvg2-dev`,
  `libayatana-appindicator3-dev`, `libxdo-dev`, `build-essential`, `pkg-config`, `libssl-dev`,
  `libasound2-dev` (ALSA headers for the audio backend).

## Quick start

```bash
npm install           # install frontend dependencies
npm run dev           # browser preview of the UI on http://localhost:1420
npm run desktop:dev   # run the Tauri desktop app (requires the Rust toolchain)
```

Checks:

```bash
npm run typecheck     # TypeScript, no emit
npm run lint          # ESLint
npm test              # Vitest unit tests
npm run build         # production frontend bundle into dist/
npm run desktop:build # Windows .exe installer (run on Windows)
cd src-tauri && cargo test
```

## Project layout

```text
.
├── src/                     # React frontend
│   ├── app/                 # Shell composition and navigation model
│   ├── core/                # Result type, errors, ids, time helpers
│   ├── diagnostics/         # Logging with local-only sinks
│   ├── platform/            # The only place that talks to Tauri
│   ├── providers/           # Music provider contracts and registry
│   ├── library/             # Local library: contracts, parsing, hooks — Milestone 2
│   ├── playback/            # Playback contract, store, queue UI glue — Milestone 3
│   ├── playlists/           # Playlist management — Milestone 4
│   ├── downloads/           # Download queue — Milestone 5
│   ├── discovery/           # Search and discovery
│   ├── lyrics/              # Lyrics — Milestone 6
│   ├── preferences/         # User preferences
│   ├── accounts/            # Account and sync interfaces (optional, later)
│   ├── storage/             # Frontend repository interfaces over SQLite
│   ├── theme/               # Design tokens, base styles, shared primitives
│   └── ui/                  # Layout components and screens
├── src-tauri/               # Rust core: window, SQLite, audio engine, commands
│   ├── migrations/          # Versioned SQL schema
│   ├── capabilities/        # Tauri permission grants
│   └── icons/               # Application icons (placeholder until brand assets land)
├── docs/                    # Architecture, design system, roadmap, development
└── .github/workflows/       # CI: typecheck, lint, tests, frontend build
```

## Documentation

- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — layers, module responsibilities, decisions.
- [docs/DESIGN_SYSTEM.md](docs/DESIGN_SYSTEM.md) — colours, typography, spacing, components.
- [docs/ROADMAP.md](docs/ROADMAP.md) — phased milestones and exit criteria.
- [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) — setup, commands, build, troubleshooting.
- [CONTRIBUTING.md](CONTRIBUTING.md) — contribution rules and review checklist.
- [AGENTS.md](AGENTS.md) — permanent rules for AI coding agents working in this repository.
- [docs/BRAND.md](docs/BRAND.md) — what the MIT licence covers, and the all-rights-reserved brand assets.
- [docs/LICENSE_DECISION.md](docs/LICENSE_DECISION.md) — the approved licence decision and its reasoning.
- [docs/CHANGELOG.md](docs/CHANGELOG.md) — milestone-by-milestone record of what actually shipped.
- [docs/WINDOWS_PLAYBACK_CHECKLIST.md](docs/WINDOWS_PLAYBACK_CHECKLIST.md) — manual audio verification
  on Windows, with a result per step. The five system-volume steps passed on real hardware against
  `ad18b1b`; the transport, device-change, and process-exit steps are still unrun.

## Licence

SONO's **source code is MIT licensed** — see [LICENSE](LICENSE). You may use, modify, and redistribute
the code, including in closed-source products, as long as the MIT copyright notice is kept.

The **SONO name, wordmark, wave symbol, application icon, and official brand assets are excluded from
the MIT licence and remain all rights reserved.** The licence grants no trademark rights, and forks
must ship under their own name and visual identity. See [docs/BRAND.md](docs/BRAND.md) for the full
terms, and [docs/LICENSE_DECISION.md](docs/LICENSE_DECISION.md) for the decision record.

Metadata matches the code licence: `"license": "MIT"` in `package.json` and `license = "MIT"` in
`src-tauri/Cargo.toml`.

Brand artwork is not in the repository yet. The icons under `src-tauri/icons/` are neutral placeholders
generated from the wordmark, not a new logo, and they are not brand assets. Do not invent a replacement
mark; see [docs/DESIGN_SYSTEM.md](docs/DESIGN_SYSTEM.md).
