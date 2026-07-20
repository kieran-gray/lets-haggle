# Let's Haggle

Let's Haggle adds live, turn-based negotiation to a merchant's existing site.
Customers and owners exchange complete proposals, seal one exact agreement, then
continue to Stripe-hosted Checkout or the merchant's own payment flow.

Read [About Let's Haggle](docs/DEVPOST_SUBMISSION.md) for the product story,
features, architecture, build process, challenges, and next steps.

## Run the deterministic demo

The demo requires Node.js 22 and npm 10 or newer. It does not need local
credentials or accounts with Clerk, Stripe, Nango, or Cloudflare.

```sh
npm ci
npm run demo
```

Wait for `Ready for the judges`, then open:

- [Customer store](http://localhost:8790)
- [Owner desk](http://localhost:4321/demo/scenario/ready)
- [Demo inbox](http://localhost:8790/mail)
- [First-run Stripe setup](http://localhost:4321/demo/scenario/setup)

Keep the customer store and owner desk open in separate tabs. Start a proposal as
the customer, answer it as the owner, then return to the customer tab to finish
the negotiation.

The demo runs the real local command, event, projection, queue, realtime, and
Checkout paths. It simulates external services at their boundaries and makes no
remote calls to Stripe, Nango, Clerk, Turnstile, or email providers. Press
`Ctrl+C` when finished.

## Development

Run commands from the repository root:

```sh
npm run dev
npm run test
npm run typecheck
npm run lint
npm run build
```

`npm run check` runs lint, formatting checks, and type checks together. Rust unit
tests run natively, while Worker builds target `wasm32-unknown-unknown`.

## Workspace

- `apps/cloud/web`: authenticated Astro owner desk
- `apps/cloud/worker`: event-sourced Rust control plane
- `apps/cloud/widget`: public offer and customer negotiation widget
- `apps/cloud/workflows`: Checkout and notification queue consumers
- `apps/cloud/demo`: secretless local demo conductor and service simulators
- `services/auth-service`: stateless Clerk token verification
- `packages/cloud-core`: browser-to-Worker negotiation contracts
- `packages/event-sourcing-rs`: event-sourcing kernel
- `packages/workers-shared`: shared Worker, auth, Durable Object, and Stripe
  clients

`apps/marketing` contains a separate static marketing site. It is not part of the
runtime or the deterministic demo.

## Documentation

- [About Let's Haggle](docs/DEVPOST_SUBMISSION.md)
- [Product scope and documentation map](docs/README.md)
- [Hackathon plan and progress](docs/MVP_PLAN.md)
