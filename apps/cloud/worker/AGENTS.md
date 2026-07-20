# AGENTS.md: Lets Haggle control plane

This Rust Cloudflare Worker serves the authenticated owner API, public offer and
merchant agreement reads, widget gateway routes, and realtime connections. It
hosts the Organisation and HaggleSession Durable Objects.

## Commands

- Build WASM: `npm run build`
- Native unit tests: `npm run test:unit`
- Worker integration tests: `npm run test -- --run`
- Lint: `npm run lint`
- Format: `npm run format`

## Rules

- Organisation owns Offer, SessionRequest, StripeConnection, and StripeCatalog
  aggregates. Clerk remains the owner identity authority.
- HaggleSession owns negotiation state, proposal history, agreement, notification,
  and Checkout handoff state.
- Aggregates emit events. Projectors build read models. External work is dispatched
  only by persisted process-manager effects during an alarm.
- Authenticated commands and queries route by `DoTarget`; public gateway routes
  construct their own scoped internal principal.
- Agreement credentials are merchant scoped and use uniform not-found responses.
- Checkout state never means paid.
- `build/` is generated.
