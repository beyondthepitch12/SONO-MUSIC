# Changelog

What actually shipped, milestone by milestone. Anything listed here was exercised on Linux unless it says
otherwise. The Windows installer is produced by `.github/workflows/windows-installer.yml`. Windows system
volume is verified on real hardware; the rest of the playback checklist is still unrun: see
`docs/WINDOWS_PLAYBACK_CHECKLIST.md`. See `docs/DEVELOPMENT.md` for the
exact commands and results.

## Milestone 3 — Playback engine (branch `milestone-3-playback`)

Added

- Rust audio engine (`src-tauri/src/playback/`) on one dedicated worker thread: `queue.rs` (order and
  selection), `session.rs` (state machine), `output.rs` (`AudioOutput` trait, rodio/CPAL implementation,
  fake output for tests), `engine.rs` (worker, request/reply channel, `sono://playback-state` events),
  and `mod.rs` (snapshot and request contracts).
- Sixteen playback commands: state, play track, play list from an index, play queue index, enqueue,
  remove from queue, clear queue, next, previous, pause, resume, stop, seek, set volume, set muted, and
  supported formats. Each returns the resulting snapshot; the worker also emits it as an event.
- Snapshots carry a monotonic `revision`; the frontend drops stale payloads so a late position tick
  cannot repaint the player with the previous track.
- Frontend playback module: contract types, IPC payload validation, revision-guarded reducer, shared
  store with `usePlayback`, `useTrackPlay`, and `useSupportedPlaybackFormats`, plus `formats.ts` for
  format gating.
- Player bar with real transport controls, a seek slider that commits on release, volume and mute,
  and honest status text (loading, backend error, browser-preview notice).
- Now-playing panel with the real queue: play an entry, remove an entry, clear the queue, current-row
  highlighting.
- Track rows can be played, paused, or added to the queue; rows with missing files or undecodable
  formats have no Play control.
- `docs/WINDOWS_PLAYBACK_CHECKLIST.md`: the manual verification that must run on Windows before
  playback is called verified.
- Transport keyboard shortcuts (Space, Ctrl+←/→, Ctrl+↑/↓, Ctrl+M, media keys) with a pure resolver
  that ignores text fields and focused buttons, plus a shortcut list in the now-playing panel.
- 62 new Rust tests (107 total) covering the queue, the state machine, every failure path, the
  `loading`-before-`playing` guarantee, real WAV decoding and seeking, and the payload contract the UI
  parses; 47 new frontend tests (99 total) for payload validation, the revision guard, format gating,
  shortcut resolution, applying an engine snapshot to the player, the row play button, and the artwork
  and table-cell layout contracts.

Changed

- `src-tauri/Cargo.toml`: `rust-version` raised from 1.85 to 1.87 (rodio 0.23) and `rodio` 0.23 added
  with only the codec features SONO uses.
- `track_by_id` in `library_repo.rs` is no longer test-only; playback resolves ids through it.
- `parseIpcError` moved to `src/core/errors.ts` so library and playback share one error mapping;
  `src/library/parse.ts` re-exports it.
- `RepeatMode` moved to `src/preferences`, where it is documented as a preference the engine does not
  honour yet.
- CI installs `libasound2-dev` and runs `cargo clippy --all-targets -- -D warnings`.

Added

- **Windows master volume.** SONO's volume slider and mute button now drive
  `IAudioEndpointVolume` on the default render endpoint: the same control as the Windows flyout and the
  media keys, so the two stay in step in both directions. The level and mute state are adopted at start
  and never written, an external change is mirrored within a tick, and the sink stays at unity so the
  level is not applied twice. Because the endpoint is a multiplier for every application on the device,
  **the volume and mute controls in SONO affect the whole PC in system mode**; the tooltip says so, and
  `docs/ARCHITECTURE.md` explains the rule.
- **Volume fallback.** If Core Audio cannot be opened, or the endpoint disappears mid-session, SONO falls
  back to its own gain at the level already chosen and reports `volumeSource: "internal"`. It keeps
  probing, so a device that comes back is adopted without a restart.
- **Continuous volume dragging.** The slider sends while the pointer is down through a coalescing sender:
  one command in flight, always the newest value, a 60 ms floor between sends, and a release that only
  flushes what the drag already sent. The reply carries the ack, so a drag no longer broadcasts a snapshot
  per step.
- `PlaybackState.volumeSource` (`"system" | "internal"`) crosses the IPC boundary so the UI can say what
  the control actually moves.

Fixed during the second Windows validation

- The volume slider did not behave like a volume control. Three causes, all in the bar:
  the slider was disabled until a track was selected, so choosing a level before pressing play did nothing;
  while muted it was pinned at zero, so dragging it moved the backend value but the audio stayed silent and
  the thumb snapped back; and the local draft was cleared the moment the request was sent, so the thumb
  jumped to the old level for the length of the round-trip. The volume is now available whenever the engine
  is, a change made while muted unmutes first, and a draft stays on screen until the backend answers.
  Verified backend behaviour: the worker applies a volume to the device immediately, re-applies it to a
  freshly opened device, and keeps it across tracks (`a_reopened_device_keeps_the_volume_the_user_chose`).
- Every transport button showed the "not allowed" cursor for the length of each click. `pending` was part of
  `canPlay`, so starting a command disabled the three transport buttons (and the seek slider) until the
  worker replied; `button:disabled { cursor: not-allowed }` then replaced the pointer under the mouse, and
  clicks made during that window were swallowed. Availability now depends only on what the backend can act
  on, and a repeated request is dropped by an in-flight guard in the store instead of disabling the button,
  so a double click cannot restart a track.
- The seek bar showed the same snap-back as the volume bar: the draft was cleared before the reply arrived.

Fixed during Windows validation

- The player bar rendered as a large empty rectangle with no track, transport, or progress, only once a
  track was loaded. `Artwork` size `md` was `width: 100%`, and in the flexible now-playing column that
  resolved to the full column width (722 px at 1920), which with the square aspect ratio became a
  722x722 px cover inside a 93 px bar. The cover took all the width, so the title block measured 0 px,
  and the oversized item pushed the transport and timeline below the bar, where the shell clipped them.
  Sizes are now fixed boxes (`sm` 34, `md` 44, `lg` 72) and `fill` is the only percentage size, used by
  the album cards whose parent already has a width.
- The track table's Length column had a shorter background and border than its neighbours. The cell was
  `display: flex`, which removes a `td` from the row box, so its height stopped matching the row. The
  cell is a table cell again, the flex layout moved to an inner span, and Format and Length have fixed
  widths so the two columns line up in every row.
- The play button in a table row showed a speaker while its own label said "Pause", and a pause icon for
  a paused track. It now shows pause while its track plays and play otherwise.
- The player showed "nothing playing" while audio was playing. The frontend validates every snapshot
  before it may repaint the player, and its queue entry required `hasArtwork` and `artworkMime` while the
  Rust `QueueEntry` sent neither. Every snapshot produced once playback started therefore failed
  validation: the command reply turned into an error and the `sono://playback-state` listener dropped the
  event in its `catch`, so the player kept the state it had before the track started.
  `PlayableTrack` and `QueueEntry` now carry the artwork metadata resolved from the library, and
  `src/playback/__fixtures__/playback-snapshot.json` is parsed by the frontend and compared field for
  field with the real serializer in Rust, so the two sides cannot drift again without a test failing.
- The event listener now logs a rejected payload instead of discarding it silently, because silence is
  what made this look like a frozen player rather than a contract error.

Not delivered in this milestone (tracked in `docs/ROADMAP.md`)

- Shuffle, repeat, gapless transitions, crossfade, and equaliser.
- Media Session / SMTC integration, so the Windows media overlay and hardware media keys do not
  control SONO.
- Queue persistence across restarts.
- Windows build and audio verification. Partly delivered: CI builds the installer, and checklist steps
  8–8d passed on a real laptop; every other checklist step is still unrun.

### Verified on Windows hardware

Checklist steps 8, 8a, 8b, 8c, and 8d passed on a real Windows laptop against the CI artifact of
`ad18b1b` on 2026-12-25: the volume slider moves the Windows endpoint while the pointer is still down, a
change made in Windows moves SONO's slider, restarting SONO leaves the machine's level alone, SONO's mute
mutes Windows, and dragging while muted keeps the chosen level for unmute. No other checklist step has
been run, so WASAPI output, device changes, and process exit remain unverified on hardware.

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
