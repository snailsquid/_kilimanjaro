# arkk.dev

Single-page portfolio prototype for **arkk.dev** ("Perfect Imperfection") built with **Rust + GPUI Web** (`wasm32-unknown-unknown` via upstream `zed-industries/zed` `gpui` / `gpui_web` / `gpui_wgpu` with WebGPU + automatic WebGL2 fallback), paired with a complete **static semantic HTML SEO shell**.

## Architecture

- **GPUI Web UI (`src/main.rs`, `src/portfolio.rs`, `src/assets.rs`)**:
  - Compiles on **stable Rust** (`default-features = false` on `gpui_platform` / `gpui_web`, so no COOP/COEP headers are required on GitHub Pages).
  - Embeds open-licensed `IBM Plex Mono` & `IBM Plex Serif` TTF fonts and 1-bit Klein-blue/white dithered risograph assets.
  - Smooth vertical scrolling, responsive desktop & mobile layouts, clickable navigation and `mailto:work@arkk.dev` CTAs.
- **Static SEO Shell (`index.html`)**:
  - Full semantic HTML (`<header>`, `<main>`, `<section>`, `<h1>`, `<h2>`, `<article>`, `<footer>`) mirroring all portfolio copy, roles, projects, services, and `mailto:work@arkk.dev`.
  - Complete `<title>`, meta description, canonical (`https://www.arkk.dev/`), Open Graph, Twitter Card, and `Person` JSON-LD structured data.
  - Styled as a graceful on-brand fallback when JS/Wasm/WebGPU/WebGL2 is unavailable; transitions cleanly to the fullscreen GPUI `<canvas>` on mount while preserving DOM crawlability and accessibility.
- **Custom Domain**: `CNAME` (`www.arkk.dev`) is preserved in the repo root and copied into `dist/CNAME` on every build.

## Prerequisites

```bash
rustup target add wasm32-unknown-unknown
brew install trunk # or: cargo install trunk --locked
```

## Build & Local Preview

Build static output to `dist/`:

```bash
trunk build --release
```

Run local dev server:

```bash
trunk serve
```

## Regenerating Visual Assets

`assets/images/` are committed in-repo for fast reproducible builds. To regenerate them from `assets/source/ryo.png` and `assets/fonts/`:

```bash
python3 scripts/generate_assets.py
```
