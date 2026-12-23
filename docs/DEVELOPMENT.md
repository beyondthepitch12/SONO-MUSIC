# Development Guide

Everything below was executed on the machine that produced Milestones 1 and 2 unless a step is
explicitly marked as untested.

## 1. Prerequisites

### All platforms

| Tool | Version used | Notes |
| --- | --- | --- |
| Node.js | 24.22.3 | 22.12+ required (`package.json` engines) |
| npm | 12.2.2 | Ships with Node 24 |
| Rust | 1.100.1 | `rust-version = 1.77.2` in `src-tauri/Cargo.toml` |
| Cargo | 1.100.1 | Installed through rustup |

Install Rust with rustup:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Windows (the release target)

1. **Microsoft C++ Build Tools** — install "Desktop development with C++" (MSVC v143 toolset and the
   Windows 10/11 SDK). The MSVC linker is mandatory; the GNU toolchain is not supported by Tauri on
   Windows.
2. **Rust MSVC toolchain** — `rustup default stable-x86_64-pc-windows-msvc`.
3. **WebView2 runtime** — preinstalled on Windows 10/11; otherwise install the Evergreen Bootstrapper.
4. **Node.js 22.12+** for the frontend build.
5. **NSIS** — not installed manually; `tauri build` downloads it into the Cargo cache on first run.

> Windows packaging has **not** been executed. There was no Windows host available while building this
> milestone. The first person to run `npm run desktop:build` on Windows must report the result.

### Linux (development only)

```bash
sudo apt-get update
sudo apt-get install -y build-essential pkg-config libssl-dev \
  libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev \
  libayatana-appindicator3-dev libxdo-dev file
```

## 2. Install and run

```bash
npm install            # frontend dependencies
npm run dev            # Vite dev server, browser preview on http://localhost:1420
npm run desktop:dev    # Tauri window pointed at the dev server
```

The browser preview has no Tauri bridge. Diagnostics reports "Running in a browser preview. Launch the
desktop shell to read storage diagnostics." instead of inventing values, and the Library screen shows
"Open SONO on the desktop" rather than a fake library, because every library call returns
`platform-unavailable` in a browser.

The file picker (`npm run dev` included) only works inside the Tauri window: the dialog plugin is a Rust
plugin, so the browser preview cannot open it. Test import and rescan with `npm run desktop:dev`.

## 3. Checks and builds

| Command | What it does | Verified |
| --- | --- | --- |
| `npm run typecheck` | `tsc --noEmit` for app and node configs | Yes |
| `npm run lint` | ESLint over the repository | Yes |
| `npm test` | Vitest unit tests (7 files, 52 tests) | Yes |
| `npm run build` | `tsc -b` plus Vite production bundle into `dist/` | Yes |
| `cd src-tauri && cargo check --all-targets` | Rust type check, warning-free | Yes |
| `cd src-tauri && cargo test` | Rust unit and integration tests (45 tests) | Yes |
| `cd src-tauri && cargo fmt --check` | Rust formatting gate (also enforced in CI) | Yes |
| `npm run desktop:build` | Windows installer via NSIS | **Not tested** (Linux container) |
| `npx tauri build --no-bundle` | Desktop binary without installer | See note below |

Note on the last row: a Linux `npx tauri build --no-bundle` was run in this environment to validate the
desktop configuration end to end. It succeeded in 2m50s and produced a 14 MB release binary at
`src-tauri/target/release/sono`. It is a Linux result and must not be reported as a Windows result.

### Where artefacts land

- Frontend: `dist/`
- Rust: `src-tauri/target/<profile>/`
- Windows installers: `src-tauri/target/release/bundle/nsis/`

### Continuous integration

`.github/workflows/ci.yml` runs two jobs: frontend checks on `ubuntu-latest` and the Rust format/test
job on `ubuntu-24.04` with the Tauri system packages installed. Both jobs passed on the first run
(workflow run 51118560724, pull request #1). If a runner image changes package names, update the apt
list in the workflow and this document together.

## 4. Library development notes

- The importer reads tags and audio properties with `lofty`; nothing is inferred from the file name
  except the title fallback for files with no title tag.
- `cargo test --lib` exercises the importer against WAV fixtures generated at test time (tags written
  with `lofty`, then read back), a broken file, an unsupported extension, and a file that disappears
  before a rescan. No sample music ships in the repository.
- Missing-file reconciliation requires a complete walk. A traversal error or a cancel leaves the
  folder's markers and `last_scanned_at` untouched and increments `incompleteScans` in the summary.
- The import tests inject traversal failures and mid-walk cancels through thread-local hooks in
  `src-tauri/src/library/import.rs` (`fail_traversal_under`, `cancel_after_discovering`, `cancel_at_root`,
  `clear_test_hooks`). A real unreadable directory cannot be produced portably: container tests run as
  root, where mode bits do not deny access. Do not leave a hook set between tests.
- Import and rescan run on a blocking worker with their own SQLite connection. Progress arrives on
  `sono://import-progress`; the frontend validates the payload and rejects unknown phases instead of
  silently dropping events.
- Cover art is written to `app_data_dir()/artwork/` and read back through `library_read_artwork` as raw
  bytes. The UI caches object URLs in a small LRU (`src/ui/components/artworkCache.ts`) and revokes them
  on eviction.
- To try the library by hand: run `npm run desktop:dev`, press **Import music** or **Add folder**, pick a
  folder of audio files, then switch between the Tracks, Albums, Artists, and Folders tabs.

## 5. Database

- File: `app_data_dir()/sono.sqlite3` (Windows: `%APPDATA%\app.sono.music\sono.sqlite3`).
- Schema version: `PRAGMA user_version`.
- Migrations: `src-tauri/migrations/*.sql`, registered in `src-tauri/src/storage/migrations.rs`.

Adding a migration:

1. Create `src-tauri/migrations/000N_description.sql` with forward-only SQL.
2. Append a `Migration { version: N, name: "...", sql: include_str!(...) }` entry.
3. Never edit an applied migration; add a new one.
4. Run `cargo test` — the migration tests assert ordering, idempotency, and table creation.

## 6. Code style

- TypeScript strict, `noUncheckedIndexedAccess`, `exactOptionalPropertyTypes`, `erasableSyntaxOnly`.
  Constructor parameter properties are not allowed; declare fields explicitly.
- Import alias `@/` maps to `src/`.
- Imports are ordered: side-effect CSS/font imports first, then external packages, then `@/` modules.
- Components: function declarations, explicit prop interfaces, `readonly` props.
- CSS: one stylesheet per component, `sono-` class prefix, BEM-ish `block__element--modifier` naming,
  values from `src/theme/tokens.css` only.
- Rust: `cargo fmt` defaults, `clippy` clean where practical, no `unwrap()` on user-facing paths.

## 7. Troubleshooting

| Symptom | Cause | Fix |
| --- | --- | --- |
| `error: linker 'link.exe' not found` (Windows) | MSVC Build Tools missing | Install "Desktop development with C++" and restart the shell |
| Blank window on Windows | WebView2 missing | Install the WebView2 Evergreen runtime |
| `failed to load libwebkit2gtk-4.1` (Linux) | Tauri system packages missing | Run the apt command in section 1 |
| Vite blocks a host (`Blocked request`) | Dev server accessed through a proxy hostname | Use `npm run dev -- --host` locally, or add `server.allowedHosts` for your proxy |
| `database is locked` | Second writer or an unfinished WAL checkpoint | Close other SONO instances; WAL allows one writer at a time |
| Import finds nothing | The folder has no files with a supported extension | Check `library_supported_formats`; unsupported files are counted as ignored, not imported |
| Every track shows "Missing file" | The drive or folder moved since the last scan | Re-add the folder, then rescan; reconnecting a network drive also works |
| Cover art missing | The file carries no embedded picture | SONO never fetches artwork; only embedded images are used |
| Slow first Rust build | 260+ crates compiled from scratch | Subsequent builds reuse `src-tauri/target/` |
| Low memory during build | 8 GB machine, dual core | Build one target at a time; do not run `cargo build` and `vite build` concurrently |

## 8. Verified environment (Milestone 2)

```text
Node.js      v24.22.3
npm          12.2.2
rustc        1.100.1 (20ddd0171 2025-11-25)
cargo        1.100.1 (3acc79c0c 2025-11-05)
Platform     Linux container (x86_64), no display server
Results      typecheck pass · lint pass · vitest 52/52 pass · vite build pass
             cargo check --all-targets pass (0 warnings) · cargo clippy --all-targets clean
             cargo test 45/45 pass
Not verified Windows installer build, Windows runtime behaviour, audio playback,
             importing a large real music collection (only generated fixtures and manual picks)
```
