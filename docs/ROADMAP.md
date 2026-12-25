# SONO Roadmap

One milestone at a time. A milestone is finished only when its exit criteria are met, checks pass, and
the documentation is updated. Do not start the next milestone while the current one has open failures.

## Milestone 0 — Repository (done)

- Repository created with a placeholder README.

## Milestone 1 — Foundation (done)

**Scope**

- Tauri 2 + React 19 + TypeScript + Vite project configured and buildable.
- Modular `src/` structure: app shell, UI, theme, core, diagnostics, platform, storage contracts,
  providers, and typed stubs for every planned feature.
- Rust core that owns SQLite, applies migrations, and answers a real `runtime_info` command.
- Design tokens implementing the SONO identity, plus a minimal, honest application shell
  (sidebar, main area, optional now-playing panel, persistent player bar).
- Documentation: README, architecture, design system, roadmap, development guide, contributing rules,
  agent rules, and the licence terms (MIT for code, all-rights-reserved brand assets).

**Exit criteria**

- `npm run typecheck`, `npm run lint`, `npm test`, `npm run build` pass.
- `cargo test` passes and `cargo check --all-targets` is warning-free.
- The shell renders with no fake content; unfinished areas name their milestone.
- Documentation matches the code.

**Status:** complete on branch `milestone-1-foundation` (pull request #1, awaiting review). Windows
packaging was not executed; no Windows host was available.

## Milestone 2 — Local library and metadata (this milestone)

**Scope**

- Rust: file picker and folder watch permissions (narrow capabilities), audio metadata parsing
  (title, artist, album, duration, track number, embedded artwork) using a maintained crate.
- Storage: track repository commands (`import_tracks`, `list_tracks`, `search_tracks`), library folder
  management, duplicate detection by path and file identity.
- Frontend: library screen with real tracks, album/artist grouping, local search, import progress and
  real error reporting.
- Real empty/error states; no placeholder rows.

**Exit criteria**

- Importing a folder with mixed formats produces correct metadata or an explicit per-file error.
- Library survives restart; deleting a file surfaces as missing rather than silently disappearing.
- Search returns local results with correct ranking and no fabricated entries.
- Tests cover the repository layer and the metadata mapping; docs updated.

**Status:** implementation complete on branch `milestone-2-local-library`, awaiting review.

Delivered:

- Rust library module (`src-tauri/src/library`): recursive discovery, per-file error isolation,
  Lofty-based tag and audio-property extraction, artwork extraction into a cache directory keyed by
  content hash, and a rescan that updates changed files and marks vanished ones missing.
- Schema v2 with metadata columns, indexes, folder scan bookkeeping, and an upgrade test from v1.
- Repository queries for tracks (search, sort, pagination), album and artist grouping, and folder
  management.
- Nine Tauri commands plus an import-progress event; the UI reads only typed `Result` values.
- Frontend library module: validated IPC parsing, formatting rules for unknown metadata, React hooks,
  and a library screen with tracks/albums/artists/folders views, import progress, and real error
  reporting. Search screen now searches the local library.
- Checks: 40 Rust tests, 50 frontend tests, typecheck, lint, and production build all pass on Linux.

Not delivered in this milestone (honest gaps):

- Automatic folder watching. `preferences.library.watchForChanges` is still a default value with no
  watcher behind it; scanning happens on import, add-folder, or an explicit rescan.
- Metadata extraction has only been exercised against generated WAV fixtures and manual imports in
  this environment. A large mixed-format collection may expose tags or containers Lofty maps
  differently; failures surface per file rather than being hidden.
- Windows packaging and runtime behaviour remain untested.

## Milestone 3 — Playback engine (in progress)

**Scope**

- Audio playback for local files, play/pause/seek/volume, gapless-ish track transitions, queue
  management, shuffle and repeat.
- Real `PlaybackState` driving `PlayerBar` and the now-playing panel; position updates from the audio
  element, never a timer pretending to play.
- Media Session integration where the platform supports it.
- Keyboard shortcuts.

**Delivered in this milestone**

- Rust audio engine on a dedicated worker thread (rodio 0.23 / cpal / Symphonia), with one output
  stream for the app lifetime and typed commands for every transport action.
- Queue with add, remove, clear, play-at-index, next, and previous; end-of-track advance; the
  3-second "restart or go back" rule; volume and mute.
- Real `PlaybackState` in the UI: the player bar, the now-playing panel, and the track lists all render
  the backend snapshot. Position comes from the audio clock at 250 ms resolution.
- Format gating: the UI disables Play for files the engine cannot decode, and the backend answers
  `unsupported-format` naming the format.
- Honest failure states: missing file, unreadable file, corrupt audio, no output device, device lost
  mid-track, seek unsupported.
- Transport keyboard shortcuts (Space, Ctrl+←/→, Ctrl+↑/↓, Ctrl+M) plus media-key handling where the
  browser reports those keys; the shortcut list is shown in the now-playing panel.
- 103 Rust tests and 80 frontend tests; the state machine is tested against a fake output so it runs
  without a sound card.

**Still open before this milestone can be marked done**

- Windows verification with real audio output. `docs/WINDOWS_PLAYBACK_CHECKLIST.md` lists the exact
  steps and has not been executed yet.
- Gapless transitions: the next track is decoded when the current one ends, so there is a short gap.
- Shuffle and repeat: the preference fields exist, the engine plays the queue once, in order.
- Media Session / SMTC integration: not implemented, so the Windows media overlay and the hardware
  media keys do not control SONO yet.
- Queue persistence: the queue lives in memory and is empty after a restart, which is why the
  roadmap exit criterion about the database is not met.

**Exit criteria**

- Controls enable only when a track is loaded; timeline reflects the real position.
- Queue operations are reflected in the database (current queue persisted).
- Playback works with the network disabled.
- Windows checklist executed and recorded.

## Milestone 4 — Playlists

**Scope**

- Create, rename, delete, reorder, add/remove tracks; playlist ordering persisted in SQLite.
- Artwork states: none, custom upload, default SONO appearance (database constraint already exists).
- Drag-and-drop ordering with keyboard alternatives.

**Exit criteria**

- Playlist edits survive restart; ordering is stable; artwork states match the database constraint.
- No stock or generated artwork is used.

## Milestone 5 — Downloads and provider adapters

**Scope**

- Provider adapter framework: capability negotiation, authorisation flow per provider, explicit
  consent before any network call.
- Download queue with real progress, pause/resume, cancellation, and honest failures.
- Legal review checklist per provider; only documented, authorised APIs.

**Exit criteria**

- A provider cannot advertise a capability it does not have.
- Failed downloads are recorded as failed with the reason; nothing is marked complete without a
  completed transfer.
- No DRM, paywall, or access-control bypass exists anywhere in the codebase.

## Milestone 6 — Lyrics, preferences, diagnostics polish

**Scope**

- Preferences persistence (`preferences` table), settings UI that actually saves, startup section.
- Lyrics model and display for locally available lyrics; no scraped or fabricated lyrics.
- Diagnostics: exportable local log file, storage health, migration history.

**Exit criteria**

- Settings persist and apply immediately; reset-to-default is explicit.
- Logs never leave the device unless the user exports them.

## Milestone 7 — Windows release hardening

**Scope**

- NSIS installer with correct icons and metadata, portable option, per-user install.
- Code signing decision (and certificate if available), auto-update decision.
- Crash reporting that is opt-in and local by default.
- Performance pass on the 8 GB / dual-core target: startup time, idle memory, large library (10k+
  tracks).

**Exit criteria**

- Installer produced and smoke-tested on a real Windows machine.
- Idle memory and startup time documented with measured numbers.

## Milestone 8 — Android

**Scope**

- Tauri 2 mobile target, `src/platform` mobile implementation, scoped storage access.
- Shared feature modules and Rust core reused; no forked UI.

**Exit criteria**

- APK builds and plays local files from device storage; desktop behaviour unchanged.

## Milestone 9 — Browser version

**Scope**

- Browser build using the File System Access API where available, IndexedDB fallback for metadata.
- Clear capability messaging: what the browser build can and cannot do.

**Exit criteria**

- Documented feature matrix per platform; no silent degradation.

## Cross-cutting work

- Accessibility audits at every milestone (keyboard, contrast, screen-reader labels).
- Dependency review before adding anything: size, maintenance, licence, and whether the standard
  library suffices.
- Keep `main` buildable; every milestone lands through a reviewed pull request.
