# Changelog

What actually shipped, milestone by milestone. Anything listed here was exercised on Linux; the Windows
installer has not been built anywhere yet. See `docs/DEVELOPMENT.md` for the exact commands and results.

## Milestone 2 — Local library and metadata (branch `milestone-2-local-library`)

Added

- Rust library core (`src-tauri/src/library/`): recursive discovery, per-file error isolation, Lofty tag
  and audio-property extraction, artwork extraction into a content-addressed cache, and rescan logic that
  updates changed files and marks vanished ones missing.
- Schema v2 (`src-tauri/migrations/0002_library_metadata.sql`) with metadata columns, indexes, folder
  scan bookkeeping, and an upgrade test from version 1.
- Track, album, artist, and folder queries (`src-tauri/src/storage/library_repo.rs`).
- Library commands and the `sono://import-progress` event (`src-tauri/src/commands/library.rs`).
- Frontend library module: types, IPC payload validation, display formatting for unknown metadata, and
  hooks (`useLibrary`, `useLibraryImport`, `useLibraryFolders`, `useDebouncedValue`).
- Library screen with import/add-folder/rescan actions, tracks/albums/artists/folders views, paging,
  sorting, local search, import progress, and real error reporting.
- Search screen backed by the local library.
- Settings shows the folders actually stored in the database.
- Reusable components: track table, album grid, artist list, folder list, artwork well with an LRU
  object-URL cache, and an import status panel.
- Design-system primitives in `src/theme/components.css`: buttons, fields, segmented tabs, badges,
  alerts, and progress bars.

Changed

- `capabilities/default.json` now grants `dialog:default` so the file/folder picker works.
- Section descriptions in the sidebar no longer imply features that do not exist.
- `docs/ARCHITECTURE.md`, `docs/DESIGN_SYSTEM.md`, `docs/ROADMAP.md`, `docs/DEVELOPMENT.md`, `README.md`,
  and `AGENTS.md` updated for the library milestone.

Fixed during review

- Missing-file reconciliation now requires a complete walk: a traversal error or an interrupted scan no
  longer marks tracks inside an unreadable subtree as missing, and no longer updates that folder's
  `last_scanned_at`. `ImportSummary.incompleteScans` (and the import panel) report the folders that were
  left alone.
- Folder discovery checks cancellation per entry, stops promptly, writes nothing, and emits no progress
  events for an abandoned scan. A cancel between two roots still reports the files discovered in the
  roots that were scanned, instead of reporting zero.

Not included

- Playback, playlists, downloads, provider adapters, folder watching, and preference persistence.
- Windows build verification.

## Milestone 1 — Foundation (branch `milestone-1-foundation`)

- Tauri 2 + React 19 + TypeScript + Vite 8 project, SQLite migration runner, design tokens, the SONO
  shell (sidebar, main area, now-playing panel, player bar), diagnostics, CI, and documentation.
