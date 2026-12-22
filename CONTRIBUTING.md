# Contributing to SONO

SONO is built in small, reviewable milestones. Contributions that respect the project principles are
welcome; contributions that add fake functionality are not.

## 1. Read first

- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — where code belongs.
- [docs/DESIGN_SYSTEM.md](docs/DESIGN_SYSTEM.md) — tokens and components.
- [docs/ROADMAP.md](docs/ROADMAP.md) — what is in scope right now.
- [AGENTS.md](AGENTS.md) — rules that also apply to humans.

## 2. Non-negotiable principles

1. **Offline-first.** Local playback must never depend on an account or a network connection.
2. **Privacy.** No advertising, analytics, tracking, or remote logging. Ever.
3. **Honesty.** No fake songs, playlists, progress, playback state, or metadata. Unfinished features
   are labelled with the milestone that delivers them.
4. **Safety.** No DRM circumvention, paywall bypass, or access-control bypass. Only authorised APIs.
5. **User data is sacred.** Never delete or overwrite user data silently; migrations are forward-only.

A pull request that violates one of these is rejected regardless of code quality.

## 3. Workflow

```bash
git switch -c feature/<short-description>
npm install
# make changes
npm run typecheck && npm run lint && npm test && npm run build
(cd src-tauri && cargo check --all-targets && cargo test)
git commit -m "feat(library): scan folders and store tracks"
git push -u origin feature/<short-description>
```

Then open a pull request against `main`. Keep the branch focused on one milestone slice; do not mix
documentation-only and behaviour changes unless they belong together.

### Commit messages

Conventional Commits, imperative mood, lower case after the type:

```text
feat(playback): add queue state model
fix(storage): reject databases from a newer schema
docs(architecture): document provider capability rules
chore(deps): bump vite to 8.4.6
refactor(ui): extract control button styles
```

### Pull requests

Include: what changed, why, how it was verified (commands and results), and anything intentionally not
done. Screenshots or short recordings for UI changes. State clearly if a platform was not tested.

## 4. Code rules

- TypeScript strict mode; no `any`, no non-null assertions without a comment explaining the invariant.
- Only `src/platform` may import `@tauri-apps/api`.
- Only the Rust core opens the database file.
- New dependencies need a justification in the pull request: size, maintenance, licence, and why the
  standard library or an existing dependency is not enough.
- New UI must use design tokens, not literal colours or sizes.
- Every new module gets at least one meaningful test unless it is pure markup.

## 5. Definition of done

- [ ] Typecheck, lint, tests, and production build pass.
- [ ] Rust checks pass and produce no warnings.
- [ ] No fake data, no placeholder behaviour presented as real.
- [ ] Documentation updated (README, architecture, design system, roadmap as applicable).
- [ ] No secrets, credentials, or personal data committed.
- [ ] Commits are descriptive and scoped.

## 6. Reporting bugs

Include the platform, the exact version (`app version`, schema version from Diagnostics), steps to
reproduce, expected versus actual behaviour, and the relevant log lines from the Diagnostics screen.
Never paste tokens or file paths containing personal information.

## 7. Licence

No licence has been selected yet; see [docs/LICENSE_DECISION.md](docs/LICENSE_DECISION.md). Until one
is approved, do not claim the project is MIT/GPL/Apache, and do not copy code whose licence is
incompatible with a future open-source release.
