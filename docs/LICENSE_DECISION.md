# Licence decision — awaiting owner approval

No `LICENSE` file exists yet and `package.json` keeps the placeholder `"license": "UNLICENSED"`.
Selecting a licence is the project owner's decision, so this document records the options and a
recommendation instead of choosing one silently.

## What needs to be decided

1. **Source code licence** — the legal terms for using, modifying, and redistributing SONO's code.
2. **Brand assets** — the SONO wordmark, wave symbol, and icon are brand identity, not code. They
   normally need a separate trademark/asset notice even when the code is permissively licensed.
3. **Third-party compatibility** — any future provider adapter or bundled library must be compatible
   with the chosen licence.

## Options

| Licence | Summary | Fit for SONO |
| --- | --- | --- |
| **MIT** | Permissive: anyone may use, modify, and redistribute, including in closed products, with attribution | Maximum adoption and the least friction for contributors and downstream packagers |
| **Apache-2.0** | Permissive plus an explicit patent grant and trademark clause | Stronger legal footing than MIT; slightly more ceremony per file |
| **GPL-3.0** | Copyleft: derivatives must stay open source | Guarantees the app stays open, but blocks some distribution models and some third-party libraries |

## Recommendation (for the owner to approve or reject)

- **Code: MIT** (or Apache-2.0 if patent protection matters). SONO's value is the product and brand,
  not the source; a permissive licence maximises adoption and makes packaging for Windows and Android
  storefronts straightforward.
- **Brand assets: all rights reserved**, with an explicit note that the wave symbol, wordmark, and
  icons are trademarks of the project and are not covered by the code licence.
- **Provider adapters:** require the adapter's own licence review before merge, because some provider
  SDKs restrict redistribution.

## What happens after approval

1. Add the chosen `LICENSE` file verbatim (no edits).
2. Set `"license"` in `package.json` and add `license` to `src-tauri/Cargo.toml`.
3. Add a short "Licence" section to `README.md` replacing the current placeholder text.
4. Add a `docs/BRAND.md` (or extend `docs/DESIGN_SYSTEM.md`) stating the brand-asset terms.
5. Update `AGENTS.md` and `CONTRIBUTING.md`, which currently instruct agents and contributors not to
   assume any licence.

Until then: do not copy code whose licence would be incompatible with a future open-source release,
and do not describe SONO as MIT, Apache, or GPL anywhere.
