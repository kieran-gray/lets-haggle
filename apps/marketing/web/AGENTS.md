# AGENTS.md: Lets Haggle marketing web

The marketing site is a static Astro application with two routes, one shared
layout, and no backend dependency.

## Active source

- `src/pages/index.astro`
- `src/pages/about.astro`
- `src/layouts/HaggleLayout.astro`
- `src/components/haggle/`
- `src/styles/base.css`
- `src/styles/haggle-home.css`
- `src/styles/haggle-about.css`

## Commands

- Development: `npm run dev`
- Build: `npm run build`
- Typecheck: `npm run typecheck`
- Format: `npm run format`
- Format check: `npm run format:check`

## Conventions

- Use the shared `HaggleLayout` for public pages.
- Keep the supplied favicon in the header, footer, and document metadata.
- Preserve the self-hosted font declarations in `base.css`.
- Customer copy must not contain em or en dashes.
- Do not add tracking, forms, remote scripts, or deployment configuration without
  explicit approval.
