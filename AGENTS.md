# AGENTS.md — permanent rules for AI coding agents

This file is the durable memory for agents working in this repository. Read it before changing
anything, and update it when you learn something that future sessions must know.

## Project facts

- Product: **SONO** — *YOUR MUSIC. OFFLINE.* Repository: `beyondthepitch12/SONO-MUSIC`.
- Stack: Tauri 2 (Rust) + React 19 + TypeScript + Vite 8 + SQLite (`rusqlite`, bundled) + plain CSS
  with design tokens.
- Targets: Windows desktop `.exe` first, Android second, browser third.
- Current milestone: **3 — playback engine implemented on a branch, awaiting review.** Milestones 1 and
  2 are merged. Local playback, the queue, and the player UI exist; shuffle, repeat, gapless playback,
  media keys, transport shortcuts, and queue persistence do not. Do not start Milestone 4 without
  explicit approval.

## Commands

```bash
npm install
npm run dev                # Vite dev server (browser preview, no Tauri bridge)
npm run desktop:dev        # Tauri window
npm run typecheck          # tsc --noEmit, app + node configs
npm run lint               # ESLint
npm test                   # Vitest (run mode)
npm run build              # tsc -b && vite build -> dist/
npm run desktop:build      # Windows installer (requires a Windows host)
cd src-tauri && cargo check --all-targets
cd src-tauri && cargo test
cd src-tauri && cargo clippy --all-targets -- -D warnings
cd src-tauri && cargo fmt
```

The Rust build needs ALSA development headers on Linux (`libasound2-dev`); without them `alsa-sys`
fails to build. CI installs it.

All of these must pass before a milestone is declared complete. Never report a Windows build result
that was not produced on Windows.

## Hard rules

1. **No fake functionality.** Never add placeholder tracks, invented metadata, simulated playback,
   fake progress, or screens that look finished but are not. Unfinished work is labelled with the
   milestone that delivers it, using `EmptyState` and the existing honest wording style.
2. **No DRM, paywall, or access-control bypass.** Providers use authorised APIs only. Metadata access
   never implies playback or download rights.
3. **Privacy.** No telemetry, analytics, crash reporting, or remote logging. Logs stay local.
4. **User data.** Migrations are forward-only and never rewritten. No silent deletion. A database from
   a newer schema is rejected, not downgraded.
5. **Layering.** Only `src/platform` imports `@tauri-apps/api`. Only the Rust core opens SQLite. UI
   components receive props and call hooks; they do not perform I/O.
6. **Dependencies.** Do not add a dependency without a documented reason. Check size, maintenance, and
   licence first. The target machine has 8 GB RAM and a low-power dual-core CPU.
7. **Licence.** Source code is MIT (`LICENSE`, `"license": "MIT"` in `package.json`,
   `license = "MIT"` in `src-tauri/Cargo.toml`). The SONO name, wordmark, wave symbol, and official
   brand assets are all rights reserved and excluded from MIT. Never relicense the code, never apply
   MIT to brand artwork, and keep `docs/BRAND.md` accurate.
8. **Brand.** The SONO wave symbol is not in the repository. Do not invent or approximate it. The
   files in `src-tauri/icons/` are neutral placeholders and must be replaced from official artwork
   with `npx tauri icon <source.png>`.
9. **Git.** Never force-push, never rewrite published history, never commit secrets. Work on a branch
   and open a pull request; do not push directly to `main`.
10. **Library data is user data.** Imports never move, rename, or delete user files. A file that
    disappears is marked missing (`missing_since`), never deleted from the database. Only explicit user
    actions (remove folder) change what SONO remembers. Never reconcile missing files after an
    incomplete or cancelled walk: an unreadable subtree is not a deleted subtree.
11. **IPC payloads are untrusted.** Everything crossing the Tauri boundary is validated in
    `src/platform/` and `src/library/parse.ts` before the UI sees it. Unknown enum values and mistyped
    fields must fail loudly; never coerce a bad payload into a plausible one.
12. **Metadata comes from files.** Embed tags are the only source of truth. The single fallback allowed
    is the file name for a missing title tag. Never guess an artist, album, or year.
13. **Playback state comes from the audio worker.** The UI never starts a position timer, never assumes
    a track is playing, and never animates a progress bar on its own. If the engine says `paused`, the
    UI shows paused. One output stream, one worker thread, one owner: do not open a second device.
14. **Only claim formats the decoder supports.** `PLAYABLE_EXTENSIONS` in
    `src-tauri/src/playback/output.rs` is the single list. The importer may catalogue more formats, but
    playback must answer `unsupported-format` for anything without a codec instead of failing quietly.
15. **Playback failures are shown, never hidden.** Every transport command returns the resulting state,
    including an `error` with a stable code. Do not swallow a playback error, retry silently, or fall
    back to a different track than the one the user asked for.
16. **Do not claim Windows playback works** until `docs/WINDOWS_PLAYBACK_CHECKLIST.md` has been executed
    on Windows and its result table filled in.

## Where code goes

| Change | Location |
| --- | --- |
| New screen | `src/ui/screens/<Name>Screen.tsx` + register in `src/app/navigation.ts` and `src/app/App.tsx` |
| New layout piece | `src/ui/layout/` with a sibling `.css` file |
| Reusable primitive | `src/ui/components/` (or `src/theme/components.css` if it is pure CSS) |
| New icon glyph | `src/ui/components/Icon.tsx` (24×24, 1.5px stroke, `currentColor`) |
| Domain logic | the owning feature module (`src/library`, `src/playback`, …) |
| Tauri call | `src/platform/` only, wrapped in a typed `Result` |
| SQL / schema | `src-tauri/migrations/000N_*.sql` + `src-tauri/src/storage/migrations.rs` |
| New Rust command | `src-tauri/src/commands/` + register in `generate_handler!` (as `commands::<module>::<fn>`) + typed TS parser |
| Library query | `src-tauri/src/storage/library_repo.rs` (fixed sort allow-list, no raw SQL from the UI) |
| Library UI piece | `src/ui/components/` (`TrackTable`, `AlbumGrid`, `ArtistList`, `FolderList`, `Artwork`) |
| Playback command | `src-tauri/src/commands/playback.rs` + `PlaybackRequest` in `src-tauri/src/playback/mod.rs` |
| Playback behaviour | `src-tauri/src/playback/session.rs` (state machine) or `queue.rs` (order); add a test in `playback/tests.rs` |
| Audio device / decoder work | `src-tauri/src/playback/output.rs` only — keep it behind `AudioOutput` |
| Playback UI state | `src/playback/store.ts` + `state.ts`; components read `usePlayback()` |
| Design value | `src/theme/tokens.css` — never hard-code colours or sizes |

## Style

- TypeScript strict with `noUncheckedIndexedAccess`, `exactOptionalPropertyTypes`,
  `erasableSyntaxOnly` (no constructor parameter properties).
- Path alias `@/` → `src/`.
- Components: named function declarations, explicit `readonly` props interfaces, no default exports.
- CSS: `sono-` prefix, one stylesheet per component, tokens only.
- Comments explain non-obvious decisions, never restate the code or narrate history.
- Rust: `cargo fmt`, no `unwrap()` on user-facing paths, document `#[allow(dead_code)]` reasons.

## Testing expectations

- New domain logic: unit tests with real code paths (no mocks unless unavoidable and justified).
- New SQL: migration tests covering creation, idempotency, and constraints.
- New UI: at minimum a rendering/behaviour test when the component has logic; pure markup may rely on
  manual verification with a screenshot.
- Library changes: `cd src-tauri && cargo test` (importer/repository tests) and `npm test` (IPC parsing,
  formatting, artwork cache). Add a fixture-based Rust test for any new metadata field.
- Playback changes: extend `src-tauri/src/playback/tests.rs` using `FakeOutput` for state-machine
  behaviour (no sound card required). Real decoding is tested with a generated WAV. Anything that needs
  a speaker is a Windows checklist step, not a unit test.
- Update `docs/DEVELOPMENT.md` and `docs/CHANGELOG.md` with any new command and its actual result.

## Before you finish

- [ ] `npm run typecheck && npm run lint && npm test && npm run build` pass.
- [ ] `cargo check --all-targets` warning-free and `cargo test` green.
- [ ] Documentation updated where behaviour changed.
- [ ] No fake data, no secrets, no licence claims beyond MIT plus the all-rights-reserved brand terms,
      no invented brand marks.
- [ ] Commit messages follow Conventional Commits; PR description states what was verified and what was
      not (especially platform-specific results).
