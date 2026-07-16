# AGENTS.md: Lets Haggle

Lets Haggle is an embeddable, turn-based negotiation layer for merchant offers.
A customer and owner exchange complete proposals, seal one exact agreement, and
either continue to Stripe-hosted Checkout or hand the agreement to the merchant's
own payment flow.

## Read first

- `docs/README.md` for product scope and decisions
- `docs/MVP_PLAN.md` for build order and milestone status
- `docs/ARCHITECTURE.md` and `docs/EVENT_SOURCING_FLOWS.md` before platform work
- `docs/SESSION_PROTOCOL.md` before negotiation work
- `docs/SECURITY_AND_ABUSE.md` before public, identity, or token work
- `docs/STRIPE_INTEGRATION.md` before payment handoff work
- `docs/PRODUCT_EXPERIENCE.md` and `docs/UI_SCREEN_PLAN.md` before interface work

Read the nested `AGENTS.md` before working inside a retained package.

## Repository shape

The repository uses a Cargo workspace and npm workspaces over one tree.

Active product packages:

- `apps/cloud/web`: authenticated Astro owner desk
- `apps/cloud/worker`: event-sourced Rust control plane
- `apps/cloud/widget`: public offer and customer negotiation widget
- `apps/cloud/workflows`: Checkout and notification queue consumers
- `apps/marketing`: public static Astro marketing site
- `services/auth-service`: stateless Clerk token verification
- `packages/cloud-core`: negotiation wire contracts
- `packages/event-sourcing-rs`: wasm event-sourcing kernel
- `packages/workers-shared`: shared Worker, auth, DO, and Stripe clients

`apps/marketing` is the public Lets Haggle marketing site. It has no deployment
configuration yet and must not be deployed until the domain and hosting resources
have been provisioned explicitly.

## Commands

Run commands from the repository root.

- Install: `npm ci`
- Deterministic demo: `npm run demo`
- Development stack: `npm run dev`
- Build: `npm run build`
- Test: `npm run test`
- Typecheck: `npm run typecheck`
- Lint: `npm run lint`
- Format: `npm run format`
- Check all: `npm run check`

Rust unit tests run natively. Worker builds use `worker-build =0.8.4` through the
Wrangler build commands.

## Architecture rules

- Cloudflare Workers target `wasm32-unknown-unknown` and use single-threaded
  `#[async_trait(?Send)]` clients where required.
- The control plane uses CQRS, DDD, and event sourcing. Aggregates decide and emit
  events. Durable Object alarms project events before dispatching persisted
  process-manager effects.
- Projectors only build read models. Email, Stripe, queue, and cross-DO work goes
  through effects and resolved result commands.
- `cloud-core` command and query variant names are browser-to-Worker contracts.
- Offers live in the Organisation Durable Object. Each negotiation lives in its
  own HaggleSession Durable Object.
- Money uses checked integer minor units. Checkout is built from the frozen server
  agreement only.
- Lets Haggle stops at Checkout ready or merchant handoff. Merchants own payment
  webhooks, payment state, receipts, fulfilment, refunds, disputes, and subscription
  lifecycle.
- Public offer and session IDs authorize nothing. Customer access uses a scoped
  participant token. Owner access uses Clerk organization membership and owner
  authorization.

## Product and code conventions

- Preserve the custom Astro `<Island>` system. Do not replace it with `client:*`.
- Keep one root read model and query per interactive island.
- Customer copy is direct, avoids em and en dashes, and never claims payment state.
- Do not add code comments unless the surrounding file already uses them.
- Prefer explicit wire fields over Serde defaults for negotiation contracts.
- Do not hand-edit lockfiles. Use Cargo or npm.
- Preserve unrelated working-tree changes and update both MVP progress docs as
  milestones advance.

## Deployment safety

Active Wrangler names use the `lets-haggle` prefix. Placeholder KV, Turnstile,
Clerk, domain, and secret values must be provisioned before deployment. Do not run
deployment or remote-resource commands from this repository without explicit user
authorization. Do not deploy the marketing site without explicit authorization.

## Never edit generated or excluded content

- `node_modules/`, `target/`, `dist/`, `build/`, `.wrangler/`, `.astro/`, `.git/`
- credential files such as `.env` and `.dev.vars`
- `services/mail-service/**`

Generated artifacts may be created by builds and tests, but they are not source.
