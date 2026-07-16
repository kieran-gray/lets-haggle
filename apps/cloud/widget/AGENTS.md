# AGENTS.md — apps/cloud/widget (`lets-haggle-widget`)

**What this is:** the public Lets Haggle entry worker and its Shadow DOM client.
It resolves a self-routing offer, requests a haggle session, rotates customer
resume credentials, proxies participant commands, and reconnects the live
Session Durable Object view.

**Language / deploys as:** TypeScript with esbuild to a Cloudflare Worker.

## Commands

- Build: `npm run build`
- Local demo: `npm run dev`
- Typecheck: `npm run typecheck`
- Test: `npm run test`

## Conventions

- Only `/v1/embed/bootstrap`, `/v1/haggles`, `/v1/haggles/:id/*`, and
  `/resume/*` are application routes. Static assets are served from `dist`.
- The loader stays small and lazy-loads the negotiation app.
- Customer access is scoped to a signed participant token. Resume links confirm
  through a POST before issuing a rotated participant token.
- Turnstile and exact-origin checks fail closed before a session request reaches
  the control plane.
- The widget stops at Checkout ready or merchant handoff. It does not infer or
  record payment completion.
