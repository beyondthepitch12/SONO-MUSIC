# SONO Architecture

Status: Milestone 2 (local library). This document describes the structure that exists and the rules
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
| `src/platform` | Runtime detection, `runtime_info` parsing, error mapping, library command wrappers, file-dialog wrapper | Implemented, unit tested |
| `src/providers` | `MusicProvider` contract, capability flags, `ProviderRegistry` | Contract + registry only; no provider adapters |
| `src/library` | Track/album/artist/folder contracts, IPC payload validation, display formatting, React hooks (`useLibrary`, `useLibraryImport`, `useLibraryFolders`) | Implemented, unit tested |
| `src/playback` | Playback state model, queue, transport commands | State model only; no audio engine (Milestone 3) |
| `src/playlists` | Playlist model and artwork kinds (`none` / `custom` / `default`) | Types + stub; Milestone 4 |
| `src/downloads` | Download job model and queue contract | Types + stub; Milestone 5 |
| `src/discovery` | Search and discovery contracts, provider fan-out | Stub; local search runs through `src/library` today, provider search is later |
| `src/lyrics` | Lyrics document model | Types + stub; Milestone 6 |
| `src/preferences` | Preference shape and defaults | Defaults + type; persistence Milestone 6 |
| `src/accounts` | Account and sync interfaces, offline default state | Interface + offline state; no implementation |
| `src/storage` | Repository contracts the frontend will call | Contracts only |
| `src/theme` | Design tokens, base styles, shared primitives | Implemented |
| `src/ui` | Layout, screens, and reusable components (track table, album grid, artist list, folder list, artwork, import status) | Library, search, settings, diagnostics implemented; playlists and downloads still placeholders |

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
| `library_supported_formats` | `string[]` | Extensions the importer accepts, taken from the metadata parser |
| `library_import_paths` | `paths: string[]` | Import explicit files or folders; returns an `ImportSummary` |
| `library_add_folder` | `path: string` | Remember a folder for later rescans (no scanning) |
| `library_remove_folder` | `path: string` | Forget a folder; tracks stay in the library |
| `library_rescan_folder` | `path: string` | Rescan one remembered folder |
| `library_rescan_all` | — | Rescan every remembered folder |
| `library_cancel_import` | — | Ask the running import to stop after the current file |
| `library_list_tracks` | `query: TrackQuery` | Page of tracks plus the unpaged total |
| `library_list_albums` | `query: SearchQuery` | Albums derived from imported tracks, with artwork references |
| `library_list_artists` | `query: SearchQuery` | Artists with track and album counts |
| `library_list_folders` | — | Remembered folders with scan state |
| `library_read_artwork` | `trackId: string` | Raw artwork bytes for one track, returned as an IPC binary response |

Import and rescan run on a blocking worker with its own SQLite connection, so the UI keeps reading a WAL
snapshot while rows are written. Progress is pushed on the `sono://import-progress` event; the payload
is the same `ImportProgress` shape the UI validates. `library_read_artwork` returns bytes rather than a
base64 string so cover art does not inflate IPC payloads by a third.


The command returns real values only. If the database cannot be opened, the app still starts and the
payload reports `databaseReady: false` with a `databaseError` message, so the Diagnostics screen shows
the truth instead of hiding the failure.

`generate_context!` validates `tauri.conf.json`, `capabilities/default.json`, and the icon set at
compile time; `cargo check` therefore proves the desktop configuration is coherent.

### Scan completeness and missing-file reconciliation

A missing marker is only written when the scan that produced it could see the whole folder. The
importer therefore records, per root, whether its walk was complete:

| Walk result | Missing-file reconciliation | `last_scanned_at` | Track rows |
| --- | --- | --- | --- |
| Every entry visited | Runs for that folder | Updated | Unseen files marked `missing_since` |
| Traversal error in any subtree | **Skipped** for that folder | Unchanged | Kept as they are |
| Cancelled during discovery | Skipped (no folder reconciled) | Unchanged | Kept as they are |
| Cancelled while reading files | Skipped (no folder reconciled) | Unchanged | Kept as they are |

An incomplete walk cannot tell "the file was deleted" apart from "the folder could not be read", so
guessing would mark a whole subtree missing. `ImportSummary.incompleteScans` reports how many folders
were left alone, and the import panel states the same count while the failure list names each
unreadable path, because a quietly skipped reconciliation would look like a successful scan. Folders
that *were* read completely are still reconciled in the same run.

Cancellation is checked once per walked entry, once before each root, and once per file, and never emits
progress during discovery: a cancel request stops the walk on the next entry instead of finishing a slow
tree first. A cancelled run reports the unique files found before the stop as `discovered`, whether the
cancel landed mid-walk or between two roots, and writes nothing.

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

### Schema v2 (current)

Version 2 adds the metadata real files carry plus the bookkeeping rescanning needs:

- `tracks`: `album_artist`, `disc_number`, `genre`, `release_year`, `format`, `bitrate_kbps`,
  `sample_rate_hz`, `artwork_mime`, `file_size_bytes`, `file_modified_ms`, `missing_since`,
  `updated_at`.
- Indexes on `title`, `album_artist`, and `missing_since`.
- `library_folders`: `last_scanned_at`, `is_missing`.

`missing_since` is the honest record of a vanished file: `NULL` means the file was present at the last
scan, a timestamp means it has been missing since then. The row is kept, shown with a badge, and only a
rescan can clear the marker. Artwork is written as files next to the database
(`app_data_dir()/artwork/<sha256>.<ext>`) and referenced by name, so the database never holds blobs.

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
| No fake libraries | Library rows come from files that were actually imported; empty states say so and name the next milestone |
| No fake downloads | Download statuses are a constrained set; nothing writes `completed` without a completed transfer |
| No invented metadata | Metadata comes from files or authorised providers only |
| No hidden failures | Storage errors surface in Diagnostics with the underlying message |

## 9. Security posture

- CSP is set in `tauri.conf.json`: `default-src 'self'`, no `unsafe-eval`, no remote script hosts,
  `object-src 'none'`, `form-action 'none'`. Only the local IPC origins and the dev server are
  allowed in `connect-src`.
- Capabilities grant `core:default` and `dialog:default`. The dialog plugin is needed to pick files and
  folders; no filesystem, shell, or HTTP plugin is enabled. SONO never enumerates a directory the user
  did not select: only paths returned by the picker, or folders the user explicitly added, are read.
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
| D11 | `lofty` for tags and audio properties | Maintained, pure-Rust, reads MP3/FLAC/M4A/OGG/WAV/AIFF metadata and properties without C bindings | A format users need is unsupported |
| D12 | Import runs on a blocking worker with its own connection, progress via events | Keeps the UI responsive during large imports and lets reads continue from the WAL snapshot | Import becomes CPU-bound enough to need a thread pool |
| D13 | Artwork stored as files, fetched as raw IPC bytes | No blobs in SQLite, no base64 inflation, and the frontend can release them with `URL.revokeObjectURL` | Thumbnails are needed for very large libraries |
| D14 | Query sorting maps to a fixed column allow-list | Sort fields never reach SQL as text, so no injection surface | Never expected |

## 11. Known gaps

- No audio engine: the player bar still renders the real idle state with disabled transport controls.
- No provider adapter, no network layer, no download transport.
- No persistence for preferences; the Settings screen shows defaults (plus the real folder list) and
  says so. Folder watching is not implemented, so `watchForChanges` is a default with no watcher behind
  it.
- Album and artist views derive from imported tracks with no aggregation cache; very large libraries
  will page tracks, and grouped views are capped at 200 rows per query.
- Icons are placeholders; the SONO wave symbol is still missing.
- Windows packaging (`npm run desktop:build`) has not been executed; no Windows machine was
  available in the environment where this foundation was built.
