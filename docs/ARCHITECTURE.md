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
│  Audio worker thread · CPAL output stream · playback queue           │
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
| `src/playback` | Playback state model, IPC validation, revision guard, shared store, track-play hook | Implemented against the Rust engine; unit tested |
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
| `playback_state` | — | Current `PlaybackSnapshot` |
| `playback_play_track` | `trackId: string` | Replace the queue with one track and start it |
| `playback_play_tracks` | `trackIds: string[]`, `startIndex?: number` | Replace the queue with a list and start at an index |
| `playback_play_queue_index` | `index: number` | Start an entry that is already queued |
| `playback_enqueue` | `trackIds: string[]` | Append tracks without starting them |
| `playback_remove_from_queue` | `index: number` | Remove one entry; removing the current track stops playback |
| `playback_clear_queue` | — | Drop the queue and stop |
| `playback_next` / `playback_previous` | — | Transport navigation (see the queue rules below) |
| `playback_pause` / `playback_resume` / `playback_stop` | — | Transport control |
| `playback_seek` | `positionMs: number` | Seek inside the current track, clamped to its duration |
| `playback_set_volume` / `playback_set_muted` | `volume: number` / `muted: boolean` | Level and mute, clamped to 0–1. In system mode this is the Windows master volume and mute, so it affects the whole PC |
| `playback_supported_formats` | — | Extensions the audio engine can decode |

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

### Volume

Two modes, decided at start by whether a platform control can be opened:

| Mode | Gain stage | Snapshot `volumeSource` | Reach |
| --- | --- | --- | --- |
| `system` (Windows with Core Audio) | `IAudioEndpointVolume` on the default render endpoint | `"system"` | Every application on the machine |
| `internal` | `rodio::Player::set_volume` on SONO's own sink | `"internal"` | SONO only |

**In system mode the player bar's volume slider and mute button are the Windows master volume and mute, so they change the level of the whole PC.** This is deliberate: it is what makes the slider, the Windows flyout, and the media keys stay in step. In the fallback mode they affect SONO alone, and the tooltip says so.

Rules that follow from having exactly one gain stage:

- **Never two gain stages.** In system mode the sink stays at `1.0` and the endpoint carries the level. Applying both would make 50 % sound like 25 %.
- **Adopt, never write, at start.** The worker reads the endpoint level and mute state once and adopts them. Starting SONO cannot change the volume of the machine, and a missing endpoint leaves the previous level untouched.
- **External changes come in.** The worker samples the endpoint every tick (250 ms) and emits `sono://playback-state` when the level moved by more than 0.005 or the mute state flipped, so the flyout, the media keys, or another application move SONO's slider.
- **Commands ack through the reply.** A `SetVolume` bumps the revision but does not broadcast, because a drag sends up to ~16 of them a second and each broadcast carries the full queue.
- **Degrade, do not fail.** If the endpoint cannot be opened, or disappears mid-session (device unplugged, audio service stopped), the session falls back to its own gain at the level the user chose and reports `internal`. It probes again every 8 ticks, so a device that comes back is adopted.

The port is `src-tauri/src/playback/volume`: a `SystemVolume` trait, the Windows implementation, and a factory that yields nothing on platforms without one. The state machine only sees the trait, so the rule set above is tested on Linux against a fake endpoint, and Android can implement the trait later.

COM is per thread. The audio worker creates the control itself, initialising an apartment-threaded apartment the same way cpal does before it opens the device; the Tauri command threads never touch Core Audio.

## Playback engine

The audio engine lives entirely in the Rust core (`src-tauri/src/playback/`). The frontend never
creates an audio element, never runs a position timer, and never assumes a track started: it renders
`PlaybackSnapshot` values that the worker produced.

#### Audio library decision

| Layer | Crate | Version | Licence | Why |
| --- | --- | --- | --- | --- |
| Output device | `cpal` | 0.18.2 (through rodio) | Apache-2.0 | The de-facto Rust audio I/O crate; WASAPI on Windows, ALSA/PipeWire on Linux |
| Decoding | `symphonia` | 0.5.5 (through rodio) | MPL-2.0 | Pure-Rust demuxers and decoders, no C toolchain, supports seeking |
| Device + decoder glue | `rodio` | 0.23.0 | MIT OR Apache-2.0 | One dependency for stream lifetime, a player with pause/seek/position/volume, and decoder setup |
| Windows master volume | `windows` | 0.62.2 | MIT OR Apache-2.0 | Core Audio `IAudioEndpointVolume` on the default render endpoint; the same crate version cpal already pulls in |

Alternatives considered:

- **Raw `cpal` + `symphonia`** gives full control but means writing the mixer, the ring buffer, the
  resampler, and the channel converter, then testing all of it. That is a large amount of real-time
  audio code for a milestone whose goal is reliable local playback.
- **rodio 0.21** is the pre-rewrite line: widely used and stable, but no longer the maintained
  branch, so fixes for Windows device changes would not arrive.
- **A C decoder stack (FFmpeg, libmpg123, libopus)** would add build complexity on Windows, licence
  questions, and a larger binary. Not justified for the formats SONO plays today.

Risk accepted and mitigated: rodio's README warns that its core engine is being rewritten (tracking
issue #901) and that the current API is under-documented. 0.23.0 is a published, stable release on the
rewritten engine (`MixerDeviceSink` + `Player`), the dependency is pinned to `0.23` so a 0.24 rewrite
cannot arrive silently, and every rodio call sits behind the `AudioOutput` trait. Replacing rodio —
with raw cpal, or with the pre-rewrite line — is a change to `output.rs` only; the queue and the state
machine never mention it.

Codec features enabled: `playback`, `mp3`, `flac`, `wav` (PCM), `vorbis` (Ogg), `mp4` (ISO-MP4 + AAC),
`symphonia-aiff`, `symphonia-alac`. Recording, dither, noise, and WAV output are off because SONO
does not use them.

#### Lifecycle and threading

```text
UI thread            Tauri async runtime        sono-audio thread
─────────            ───────────────────        ─────────────────
playback_play_track ─▶ spawn_blocking ─────────▶ recv request
                       (waits for reply)         ├─ load file (Symphonia)
                                                 ├─ start source
                       ◀──── reply: snapshot ────┤
                                                 ├─ emit sono://playback-state
                                                 └─ every 250 ms: sample position,
                                                    detect end of track, emit if changed
```

- One `PlaybackEngine` is created in `setup` and owned by `AppState`. It spawns the `sono-audio`
  thread and keeps a channel handle.
- The thread owns the `MixerDeviceSink` (the CPAL stream) and the `Player`. The device is opened once,
  on the first play, and stays open for the app lifetime; no command opens a stream, so switching
  tracks costs a decode, not a device re-initialisation.
- Commands are applied in arrival order on that single thread, so a burst of `next`/`pause`/`seek`
  cannot interleave. Each command is answered with the resulting snapshot.
- Commands run inside `spawn_blocking`, so waiting for a decoder never blocks the UI or the async
  runtime's worker threads.
- The worker never touches SQLite. Track ids are resolved to paths in the command layer (a short
  read), and the resolved list is what the worker holds. A long import or a busy database therefore
  cannot stall audio, and audio cannot hold a database lock.
- On `RunEvent::Exit` the app asks the worker to stop and release the device; `Drop` for the engine
  also shuts the thread down, so a panic in the UI cannot leave a stream running.

#### Queue rules

| Action | Result |
| --- | --- |
| Play a track | Queue becomes that single track, index 0, playback starts |
| Play a list from a row | Queue becomes the list, index is the row, playback starts |
| Add to queue | Appends; with an empty queue the first appended track is selected but **not** started |
| Remove an entry | Earlier entries shift the index; removing the current track stops playback and clears the selection |
| Clear | Queue and selection empty, output stopped |
| Next | Next entry, or `ended` when the current track is the last one |
| Previous | Restarts the current track if it has played **3 s or more**; otherwise the previous entry; on the first entry it restarts |
| Track ends | Advances exactly once; on the last entry the status becomes `ended` at the track's duration |

The 3-second threshold matches what listeners expect from a "back" button: a short press means "the
previous track", a press later in the song means "start this one again". It is a single constant
(`PREVIOUS_RESTART_THRESHOLD`) so the behaviour is testable and documented in one place.

Repeat and shuffle are **not** implemented in this milestone. The preference type keeps the fields so
they do not silently vanish, and the engine plays the queue once, in order.

#### IPC and event rules

- Commands carry user intent and return the resulting snapshot, so the caller always knows what the
  backend did even if an event is lost.
- `sono://playback-state` carries the same snapshot for changes the UI did not ask for: position
  ticks, end of track, device loss.
- Every snapshot has a `revision` that increases with each change. The frontend drops any payload
  with a lower revision than the one it shows, so a late tick from the previous track can never
  repaint the player with the old title.
- Position is sampled four times a second (250 ms) while playing and not at all while idle or paused:
  smooth enough for the progress bar, quiet enough for a low-power laptop.
- The UI subscribes once, in `src/playback/store.ts`, and every component reads that store. The
  subscription returns an unsubscribe function and tolerates a missing Tauri bridge.

#### Keyboard shortcuts

| Keys | Action |
| --- | --- |
| `Space` | Play or pause |
| `Ctrl + →` / `Ctrl + ←` | Next / previous track |
| `Ctrl + ↑` / `Ctrl + ↓` | Volume up / down in 5% steps |
| `Ctrl + M` | Mute or unmute |
| Media keys | Play/pause, next, previous when the platform reports them |

The mapping is a pure function in `src/playback/shortcuts.ts`, so it is unit tested without a DOM.
Keys are ignored while focus is in a text field, a select, or a focused button or slider, because those
elements already use Space and the arrows for their own behaviour. Global media keys and the Windows
media overlay need Media Session integration, which is not implemented.

#### Supported formats

Decodable today: MP3, FLAC, WAV, AIFF, M4A/MP4 (AAC and ALAC), OGG/OGV Vorbis.

Imported but **not** playable yet: Opus, Speex, APE, WavPack, Musepack, and raw ADTS `.aac`. The
importer accepts them because they are legitimate music files and the metadata reader understands
them, but the decoder stack has no codec for them. The UI disables their Play control and the backend
returns `unsupported-format` with the format named, rather than failing silently or pretending to
play. Adding Opus would mean the `symphonia-adapter-libopus` C adapter; that is a later decision, not
a hidden gap.

#### Failure handling

| Situation | What happens |
| --- | --- |
| Track id no longer in the library | `track-not-found`, nothing changes |
| Track marked missing by a scan | `track-missing`, nothing changes |
| File vanished or unreadable | `track-unavailable` before the decoder runs |
| Format without a decoder | `unsupported-format`, named in the message |
| Corrupt or truncated audio | `playback-failed` with the decoder's reason; the queue is kept so the user can retry |
| No output device / device removed mid-track | `audio-device-unavailable`; the dead stream is dropped and the next play opens a fresh one |
| Seek not supported by the decoder | `seek-failed`, playback continues |
| Track removed from the queue while playing | Playback stops instead of silently starting something else |

A failure never panics the app: the worker records the error in the state, the player shows the
message, and the rest of SONO keeps working.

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
| D15 | rodio 0.23 for playback, with cpal 0.18 and Symphonia 0.5 underneath | One maintained dependency covers device lifetime, decode, seek, position, and volume; pure-Rust decoding avoids a C toolchain on Windows | rodio 0.24 changes the API, or a needed codec (Opus) forces a different stack |
| D16 | Audio runs on one dedicated worker thread, owned by `AppState` | The device opens once, commands are serialised, and a slow decode never blocks the UI or a command thread | Multiple simultaneous outputs are required (not planned) |
| D17 | Commands resolve tracks to paths before queueing; the worker has no database access | Audio cannot hold a SQLite lock, and a long import cannot stall playback | Playback needs live library data mid-stream (it does not) |
| D18 | Snapshots carry a monotonic `revision`; the UI drops older ones | Late events cannot overwrite a newer track, which is the classic cause of a player showing the wrong song | Never expected |
| D19 | `AudioOutput` trait with a fake implementation for tests | The full queue and state machine are tested on machines without a sound card; only real output needs Windows | A second platform backend (Android Media3) needs its own trait implementation |
| D20 | Playback advertises fewer formats than the importer accepts | The importer should not reject files it can catalogue, but the player must not claim a codec it lacks; unsupported files fail with a named error | An Opus/APE decoder is added |

## 11. Known gaps

- Playback is implemented but only verified on Linux without a sound card: decoding, seeking, and the
  state machine are tested, real Windows output is not. See `docs/WINDOWS_PLAYBACK_CHECKLIST.md`.
- No repeat, shuffle, crossfade, gapless transitions, equaliser, or audio effects. The queue plays
  once, in order.
- No Media Session / SMTC integration, so the Windows media overlay and hardware media keys do not
  control SONO; no "resume where you left off" persistence.
- Opus, Speex, APE, WavPack, Musepack, and raw ADTS AAC are imported but not playable.
- No provider adapter, no network layer, no download transport.
- No persistence for preferences; the Settings screen shows defaults (plus the real folder list) and
  says so. Folder watching is not implemented, so `watchForChanges` is a default with no watcher behind
  it.
- Album and artist views derive from imported tracks with no aggregation cache; very large libraries
  will page tracks, and grouped views are capped at 200 rows per query.
- Icons are placeholders; the SONO wave symbol is still missing.
- Windows packaging (`npm run desktop:build`) has not been executed; no Windows machine was
  available in the environment where this foundation was built.
