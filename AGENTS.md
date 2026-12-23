# AGENTS.md — permanent rules for AI coding agents

This file is the durable memory for agents working in this repository. Read it before changing
anything, and update it when you learn something that future sessions must know.

## Project facts

- Product: **SONO** — *YOUR MUSIC. OFFLINE.* Repository: `beyondthepitch12/SONO-MUSIC`.
- Stack: Tauri 2 (Rust) + React 19 + TypeScript + Vite 8 + SQLite (`rusqlite`, bundled) + plain CSS
  with design tokens.
- Targets: Windows desktop `.exe` first, Android second, browser third.
- Current milestone: **1 — foundation complete, awaiting review.** No library scanning, no audio
  engine, no downloads. Do not start Milestone 2 without explicit approval.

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
cd src-tauri && cargo fmt
```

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
| New Rust command | `src-tauri/src/lib.rs` (or a module) + `generate_handler!` + typed TS parser |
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
- Update `docs/DEVELOPMENT.md` with any new command and its actual result.

## Before you finish

- [ ] `npm run typecheck && npm run lint && npm test && npm run build` pass.
- [ ] `cargo check --all-targets` warning-free and `cargo test` green.
- [ ] Documentation updated where behaviour changed.
- [ ] No fake data, no secrets, no licence claims beyond MIT plus the all-rights-reserved brand terms,
      no invented brand marks.
- [ ] Commit messages follow Conventional Commits; PR description states what was verified and what was
      not (especially platform-specific results).
