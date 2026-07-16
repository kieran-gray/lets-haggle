# Lets Haggle

An embeddable negotiation layer for merchant offers. Customers and owners exchange
complete proposals, seal one exact agreement, then continue to Stripe-hosted
Checkout or a merchant-managed payment flow.

## Start the deterministic demo

```sh
npm ci
npm run demo
```

Open `http://localhost:8788/?preview=entry`. Counter the seeded Northline Studio
offer, receive its deterministic owner response, accept the proposal, and follow
the local Checkout handoff.

## Active workspace

- `apps/cloud/web`: authenticated owner desk
- `apps/cloud/worker`: event-sourced control plane
- `apps/cloud/widget`: customer offer and negotiation widget
- `apps/cloud/workflows`: Checkout and notification consumers
- `apps/marketing`: public static Astro marketing site
- `services/auth-service`: Clerk token verification
- `packages/*`: shared contracts, event sourcing, and Worker utilities

`apps/marketing` contains the Lets Haggle landing and About pages. It has no
deployment configuration yet.

See [docs/README.md](docs/README.md) and [docs/MVP_PLAN.md](docs/MVP_PLAN.md) for
product decisions and current milestone status.
