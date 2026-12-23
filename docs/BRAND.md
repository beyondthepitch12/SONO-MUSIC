# SONO brand usage

The SONO source code is licensed under the MIT licence (see [LICENSE](../LICENSE)). **The SONO name,
wordmark, wave symbol, application icon, and other official brand assets are not part of that
licence.**

## What the MIT licence covers

- Everything in this repository that is source code: the React/TypeScript frontend, the Rust core,
  database migrations, tests, build configuration, and the documentation.
- You may use, modify, and redistribute that code, including in closed-source products, provided the
  MIT copyright notice stays with it.

## What it does not cover

The following are **all rights reserved** by the SONO project. They are excluded from the MIT grant:

| Asset | Status |
| --- | --- |
| The name **SONO** and the tagline **YOUR MUSIC. OFFLINE.** | Not licensed for reuse; no trademark rights are granted |
| The SONO wordmark and the silver/white flowing wave symbol | All rights reserved; official artwork is not in this repository yet |
| Official application icons and installer artwork | All rights reserved; placeholders in `src-tauri/icons/` are not brand assets |
| Screenshots, marketing images, and the official visual identity | All rights reserved |

Do not use these assets to name, brand, or promote a fork or derivative product, and do not imply
endorsement by the SONO project.

## Placeholders in this repository

`src-tauri/icons/` currently holds neutral placeholders generated from the wordmark, and
`src/assets/brand/README.md` describes the official asset names that are still missing. These
placeholders exist so the build works; they are not a licence to create SONO-branded artwork. See
[docs/DESIGN_SYSTEM.md](DESIGN_SYSTEM.md) for the rule against inventing a replacement wave symbol.

## Using the code without the brand

A fork may use the MIT-licensed code, but must ship under its own name, its own icons, and its own
visual identity. Replace the placeholder icons, the wordmark component (`BrandWordmark`), and the
product name in `src-tauri/tauri.conf.json` before distributing it.

## Questions

If you need permission to use the SONO name or artwork (for example in an article, package, or
distribution), ask the project owner first. Nothing in this document grants that permission.
