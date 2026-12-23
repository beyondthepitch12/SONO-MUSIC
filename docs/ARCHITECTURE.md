# SONO Architecture

Status: Milestone 1 (foundation). This document describes the structure that exists and the rules
that later milestones must follow. Sections marked **(planned)** are not implemented yet.

## 1. Constraints that shape the design

| Constraint | Consequence |
| --- | --- |
| 8 GB RAM, low-power dual-core development machine | No heavy frameworks, no background indexers by default, small dependency tree, Vite only for the frontend |
| Offline-first | Local SQLite is the source of truth; no network call may be required to play local music |
| Windows first, Android and browser later | Platform-specific code isolated behind `src/platform` and the Rust core |
| Privacy | No telemetry, no remote logging, no account requirement |
| Honesty | UI never renders state it cannot verify; unfinished features are labelled |
| Safety | Providers may only use authorised APIs; no DRM or access-control bypass |

## 2. Layers

```text
┌──────────────────────────────────────────────────────────────────────┐
│  UI layer (src/ui, src/app)                                          │
│  AppShell · Sidebar · PlayerBar · NowPlayingPanel · screens          │
└───────────────────────────────┬──────────────────────────────────────┘
                                │ props / hooks (no direct I/O)
┌───────────────────────────────▼──────────────────────────────────────┐
│  Feature modules (src/library, playback, playlists, downloads,        │
│  discovery, lyrics, preferences, accounts)                           │
│  Domain types, use cases, and state. Replaceable per module.          │
└───────────────────────────────┬──────────────────────────────────────┘
                                │
┌───────────────────────────────▼──────────────────────────────────────┐
│  Services                                                           │
│  src/storage (repository contracts) · src/providers (adapters)        │
│  src/diagnostics (logging) · src/core (Result, errors, ids, time)     │
└───────────────────────────────┬──────────────────────────────────────┘
                                │ src/platform — the only Tauri boundary
┌───────────────────────────────▼──────────────────────────────────────┐
│  Rust core (src-tauri)                                               │
│  Window · SQLite connection · migrations · typed commands            │
└──────────────────────────────────────────────────────────────────────┘
```

Rules:

1. UI components render props and call hooks. They do not import `@tauri-apps/api` directly.
2. Feature modules own their domain logic and expose a small surface. Cross-module calls go through
   those surfaces, not through internal files.
3. Only `src/platform` may import Tauri APIs. This keeps the browser preview working and makes the
   Android port a matter of adding a second platform implementation.
4. Only the Rust core touches the database file. The frontend asks for typed results, never raw SQL.

## 3. Frontend module responsibilities

| Path | Responsibility | State in Milestone 1 |
| --- | --- | --- |
| `src/app` | Shell composition, navigation model (`navigation.ts`), screen switching | Implemented |
| `src/core` | `Result` type, `SonoError`, id generation, time formatting | Implemented, unit tested |
| `src/diagnostics` | `createLogger`, console sink, bounded memory sink, `diagnosticsBuffer` | Implemented, unit tested |
| `src/platform` | Runtime detection, `runtime_info` parsing, error mapping | Implemented, unit tested |
| `src/providers` | `MusicProvider` contract, capability flags, `ProviderRegistry` | Contract + registry only; no provider adapters |
| `src/library` | Track and album models, import pipeline, library queries | Types + stub; scanning is Milestone 2 |
| `src/playback` | Playback state model, queue, transport commands | State model only; no audio engine (Milestone 3) |
| `src/playlists` | Playlist model and artwork kinds (`none` / `custom` / `default`) | Types + stub; Milestone 4 |
| `src/downloads` | Download job model and queue contract | Types + stub; Milestone 5 |
| `src/discovery` | Search and discovery contracts | Stub; Milestone 2 (local search) |
| `src/lyrics` | Lyrics document model | Types + stub; Milestone 6 |
| `src/preferences` | Preference shape and defaults | Defaults + type; persistence Milestone 6 |
| `src/accounts` | Account and sync interfaces, offline default state | Interface + offline state; no implementation |
| `src/storage` | Repository contracts the frontend will call | Contracts only |
| `src/theme` | Design tokens, base styles, shared primitives | Implemented |
| `src/ui` | Layout and screens | Implemented shell, honest placeholders |

Every stub file states what is missing and which milestone delivers it. Do not fill a stub with
fake data to make a screen look finished.

## 4. Rust core

`src-tauri/src` owns:

- the window and its configuration (`tauri.conf.json`);
- the SQLite connection, pragmas, and migrations (`storage/mod.rs`, `storage/migrations.rs`);
- typed commands exposed to the frontend.

Current command surface:

| Command | Payload | Purpose |
| --- | --- | --- |
| `runtime_info` | `RuntimeInfo` | App version, Tauri version, platform, database path, schema version, storage error |

The command returns real values only. If the database cannot be opened, the app still starts and the
payload reports `databaseReady: false` with a `databaseError` message, so the Diagnostics screen shows
the truth instead of hiding the failure.

`generate_context!` validates `tauri.conf.json`, `capabilities/default.json`, and the icon set at
compile time; `cargo check` therefore proves the desktop configuration is coherent.

## 5. Storage

### Location

`app_data_dir()/sono.sqlite3`, resolved by Tauri per platform:

- Windows: `%APPDATA%\app.sono.music\sono.sqlite3`
- Linux: `~/.local/share/app.sono.music/sono.sqlite3`
- macOS: `~/Library/Application Support/app.sono.music/sono.sqlite3`

### Pragmas

`journal_mode = WAL`, `foreign_keys = ON`, `synchronous = NORMAL`. WAL keeps reads fast while writes
are in flight, which matters once library scans run.

### Migrations

- Versioned, forward-only, embedded with `include_str!` from `src-tauri/migrations/`.
- The applied version lives in `PRAGMA user_version`; there is no bookkeeping table.
- Each migration runs in a transaction, so a failure leaves the previous version intact.
- A database newer than the binary is rejected instead of being silently downgraded.

### Schema v1

`tracks`, `playlists`, `playlist_tracks`, `downloads`, `preferences`, `library_folders`.

Schema rules:

- `playlists.artwork_kind` is constrained to `none`, `custom`, `default`, and `custom` requires
  `artwork_path`. Playlist artwork states are enforced by the database, not only by the UI.
- `downloads.status` is constrained to the real lifecycle states; there is no "fake complete".
- Rows are never deleted implicitly by the app; user data removal is always an explicit action.

## 6. Providers

```ts
interface MusicProvider {
  readonly id: string;
  readonly displayName: string;
  readonly capabilities: ProviderCapabilities;
}
```

- Providers are registered in `ProviderRegistry`; duplicate ids throw `DuplicateProviderError`.
- Capabilities are explicit flags, so the UI can say what a provider actually supports.
- A provider adapter may only use documented, authorised APIs. Metadata availability does not imply
  playback or download rights; each capability must be granted separately.
- No adapter ships in Milestone 1. Adding one is a milestone of its own with its own legal review.

## 7. Platform isolation

- `isDesktopRuntime()` detects the Tauri bridge; `readDesktopRuntimeInfo()` returns a typed `Result`.
- The browser build works today for UI development and degrades honestly: Diagnostics reports that
  runtime data is unavailable.
- Android: the plan is to keep React and all feature modules, replace `src/platform` with a mobile
  implementation, and reuse the Rust core through Tauri 2 mobile support. Nothing in the UI may
  assume a Windows filesystem layout.

## 8. Honesty rules encoded in the architecture

| Rule | How it is enforced |
| --- | --- |
| No fake playback | `PlayerBar` renders the real `INITIAL_PLAYBACK_STATE` and disabled transport controls until an engine exists |
| No fake libraries | Screens render empty states naming the milestone that delivers the feature |
| No fake downloads | Download statuses are a constrained set; nothing writes `completed` without a completed transfer |
| No invented metadata | Metadata comes from files or authorised providers only |
| No hidden failures | Storage errors surface in Diagnostics with the underlying message |

## 9. Security posture

- CSP is set in `tauri.conf.json`: `default-src 'self'`, no `unsafe-eval`, no remote script hosts,
  `object-src 'none'`, `form-action 'none'`. Only the local IPC origins and the dev server are
  allowed in `connect-src`.
- Capabilities grant `core:default` only. No filesystem, shell, HTTP, or dialog plugin is enabled yet;
  each will be added with the narrowest permission set when its milestone needs it.
- No secrets in the repository; `.gitignore` covers `.env*`, keys, and certificates.

## 10. Decisions

| # | Decision | Rationale | Revisit when |
| --- | --- | --- | --- |
| D1 | Tauri 2 instead of Electron | Far smaller binary and idle memory; native WebView2 on Windows; Rust core suits SQLite and future audio work | A required feature is unavailable in WebView2 |
| D2 | React 19 + TypeScript + Vite | Typed UI with the fastest available dev loop; no framework lock-in | Never expected |
| D3 | Plain CSS with custom properties instead of Tailwind/CSS-in-JS | Zero runtime cost, tokens are the single source of identity, small bundle | Design system outgrows hand-written CSS |
| D4 | SQLite owned by Rust via `rusqlite` (bundled) | No SQL in the frontend, migrations tested in Rust, no system SQLite dependency | Mobile needs a different binding |
| D5 | `PRAGMA user_version` instead of a migrations table | One less table, self-describing database, simple runner | Multiple writers or branching migrations appear |
| D6 | No state library yet | Shell state is two `useState` values; adding Redux/Zustand now would be speculative | Playback queue and library need shared state |
| D7 | No router yet | Section switching is a typed `switch`; deep links do not exist | Deep links or history are required |
| D8 | One `Result<T, SonoError>` type instead of throwing | Explicit error handling at platform and storage boundaries | Never expected |
| D9 | Placeholder icons generated from the wordmark | The brand wave symbol is not in the repository; inventing one is forbidden | Brand assets are provided |
| D10 | Code MIT, brand all rights reserved | Permissive code licence maximises adoption; the name, wordmark, and wave symbol stay protected. Owner approved | Apache-2.0 if a patent grant becomes necessary |

## 11. Known gaps

- No audio engine, no file access, no metadata parser, no library scanner.
- No provider adapter, no network layer, no download transport.
- No persistence for preferences; the Settings screen shows defaults and says so.
- Icons are placeholders; the SONO wave symbol is still missing.
- Windows packaging (`npm run desktop:build`) has not been executed; no Windows machine was
  available in the environment where this foundation was built.
