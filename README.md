# arkk.dev — Perfect Imperfection

Single-page static portfolio prototype for **arkk.dev**, built with **Astro** and zero client-side JavaScript.

## Design System

- **Palette**: Electric cobalt blue (`#0000FE`, `#0000E5` → `#3400E5`), chalk white (`#FFFFFF`, `#E8EAF4`), and restrained coral-orange highlight accents (`#F8432E` → `#FFB182`) placed strictly at one editorial focal point per section.
- **Typography**: `American Typewriter` (with self-hosted `Courier Prime` fallback) for progressive left-to-right blurred display headings, and self-hosted `PT Mono` for terminal and body copy.
- **Textures & Imagery**: Risograph paper grain overlay, architectural `1px` hairline grid & crop marks, and a native-grid 1-bit dithered portrait (`375×655`).

## Local Development

```bash
npm install
npm run dev
```

## Type Check & Production Build

```bash
npm run check
npm run build
npm run preview
```

## Deployment (Cloudflare Pages)

Deployed via **Cloudflare Pages** directly from GitHub with canonical apex URL `https://arkk.dev` (`www.arkk.dev` redirects to `https://arkk.dev`).

- **Build command**: `npm run build`
- **Build output directory**: `dist`
