# Licence decision — approved

**Status:** approved by the project owner.

- **Source code: MIT.** The full text is in [LICENSE](../LICENSE); `package.json` declares
  `"license": "MIT"` and `src-tauri/Cargo.toml` declares `license = "MIT"`.
- **Brand assets: all rights reserved.** The SONO name, wordmark, wave symbol, official icons, and
  marketing imagery are **not** covered by the MIT licence and grant no trademark rights. The terms are
  spelled out in [docs/BRAND.md](BRAND.md).

## Why this arrangement

1. **Code licence** — a permissive licence maximises adoption, keeps the desktop and Android packaging
   paths free of copyleft obligations, and keeps contribution friction low. SONO's value is the product
   and the brand, not exclusivity over the source.
2. **Brand assets** — the wave symbol and wordmark are how users recognise SONO. Keeping them outside
   the code licence stops a fork from trading on the brand while still letting it use the code.
3. **Honesty** — the repository previously said "no licence selected". That statement is now wrong and
   has been replaced everywhere it appeared: `README.md`, `CONTRIBUTING.md`, `AGENTS.md`, and
   architecture decision D10.

## What is licensed and what is not

| Item | Terms |
| --- | --- |
| Frontend, Rust core, migrations, tests, build config, documentation | MIT (see [LICENSE](../LICENSE)) |
| SONO name, tagline, wordmark, wave symbol, official icons, marketing images | All rights reserved (see [BRAND.md](BRAND.md)) |
| Neutral placeholder icons in `src-tauri/icons/` | Part of the source tree, MIT; not brand assets |
| Third-party dependencies | Their own licences, unchanged |

## Consequences for contributors

- Code contributions are accepted under the MIT licence; see [CONTRIBUTING.md](../CONTRIBUTING.md).
- New dependencies must be compatible with MIT distribution, so check their licence before adding one.
- Do not add official brand artwork to the repository without the owner's approval, and do not describe
  the brand as open source.

## Still open

- Trademark registration and formal brand guidelines live outside this repository.
- Provider adapters that wrap third-party SDKs need their own licence review before merge, because some
  SDKs restrict redistribution even when the surrounding code is MIT.
