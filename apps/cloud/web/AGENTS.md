# AGENTS.md: Lets Haggle owner desk

**What this is:** the authenticated Lets Haggle owner desk. It is an Astro SSR
Cloudflare Worker with React islands for offer editing and live negotiation.

## Commands

- Dev: `npm run dev`
- Wrangler dev: `npm run dev:wrangler`
- Build: `npm run build`
- Typecheck: `npm run typecheck`
- Test: `npm run test`
- Lint: `npm run lint:check`

## Conventions

- Use `<Island name="…">`, not Astro `client:*` directives.
- Shared browser API modules must not import `cloudflare:workers`.
- Owner reads use TanStack Query and the Organisation realtime socket. Customer
  session realtime stays in the haggle desk.
- Errors retain the current screen through `DataView`, `DataError`, and toasts.
- Customer-facing copy avoids em and en dashes and does not claim payment state.
- The primary product navigation is Haggles and Offers. Organisation-wide
  integration controls live in the Settings menu.
