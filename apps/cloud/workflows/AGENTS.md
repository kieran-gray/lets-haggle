# AGENTS.md: Lets Haggle Workflows

This Rust Cloudflare Worker consumes the commerce and notification queues. It
creates Stripe-hosted Checkout Sessions from frozen agreement jobs and sends
customer or owner notifications, then records outcomes on HaggleSession.

## Commands

- Build WASM: `npm run build`
- Native unit tests: `npm run test:unit`
- Lint: `npm run lint`
- Format: `npm run format`

## Rules

- Queue handlers must remain idempotent and classify terminal versus retryable work.
- Checkout uses the connected account, inline price data, and a stable Stripe
  idempotency key from the frozen job.
- Stripe metadata contains only opaque agreement identity, version, and terms hash.
- The merchant owns payment webhooks and all post-handoff payment state.
- Notification rejection must not block or invalidate a negotiation.
- `build/` is generated.
