# Lets Haggle

An embeddable negotiation layer for merchant offers. Customers and owners exchange
complete proposals, seal one exact agreement, then continue to Stripe-hosted
Checkout or a merchant-managed payment flow.

## Start the deterministic demo

Requires Node.js 22 and npm 10 or newer. The local demo needs no `.env`,
`.dev.vars`, Clerk account, Stripe account, Nango account, or Cloudflare
credentials.

```sh
npm ci
npm run demo
```

The first start builds the Rust Workers, owner app, and widget, then seeds the
real local command, event, projection, queue, and Checkout paths. Wait for
`Ready for the judges`, then open:

- Customer store: [http://localhost:8790](http://localhost:8790)
- Owner desk: [http://localhost:4321](http://localhost:4321)
- Demo inbox: [http://localhost:8790/mail](http://localhost:8790/mail)
- First-run Stripe setup:
  [http://localhost:4321/demo/scenario/setup](http://localhost:4321/demo/scenario/setup)

The default owner desk contains three active Stripe-backed offers, a customer
counter awaiting the owner, and a sealed example with Checkout ready.

For the complete manual path:

1. In the customer store, select **Annual creative partnership** and press
   **Haggle with me**.
2. Enter any valid demo email, open the negotiation, remove the optional priority
   item or adjust an allowed amount, and send the complete counteroffer.
3. Open the owner desk, choose the new **Your turn** Haggle, then counter or
   accept it.
4. Return to the still-open customer dialog. The owner decision arrives through
   the real realtime transport. Accept the exact proposal.
5. Open the resulting local Stripe Checkout mirror and compare its lines with the
   frozen agreement. The mirror deliberately never claims payment succeeded.

Use the **First-run Stripe setup** link to rehearse the required blocking setup
flow and local Stripe App OAuth permission screen. Use **Demo inbox** to inspect
notification delivery. Press `Ctrl+C` when finished; local state is ephemeral and
the next run starts clean.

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
