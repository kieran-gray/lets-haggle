# Lets Haggle

> Status: product and architecture proposal, 2026-07-16. This folder is the
> starting point for a separate project. It does not describe shipped
> SearchCrucible functionality.

Lets Haggle is an embeddable, turn-based negotiation layer for configurable
software offers. A visitor opens a centered dialog from a merchant's site,
submits a contact email behind Turnstile, and trades products, quantities, and
prices with the offer owner. When both sides agree on one exact proposal, Lets
Haggle creates a Stripe-hosted Checkout Session for that agreement.

The product is feasible, including custom Stripe Checkout. The difficult part is
not changing an amount. It is preserving participant authorization, consent,
commercial terms, payment correctness, and customer trust while two people
asynchronously edit the same deal.

## Recommended product position

The strongest promise is not "everyone gets a secret price." It is:

> Build a package that fits, agree the exact terms together, then pay securely.

This gives the customer control without suggesting that the listed price was
inflated or that better negotiators deserve preferential treatment. Every
customer should retain a clear fixed-price path. Haggling is an optional route to
a differently shaped package, not a toll before purchase.

## Decisions proposed for the first release

1. Target B2B digital services and SaaS subscriptions first. Do not support
   physical goods, shipping, existing-subscription amendments, or marketplaces in
   the first release.
2. Activate the session immediately after the Turnstile-gated request and Session
   DO commit. Treat the submitted address as unverified contact data, not customer
   identity. Send the customer a single-use resume link and notify the owner with a
   Clerk-protected route. Turnstile is an abuse signal, while the random scoped
   participant token authorizes customer actions.
3. Use Stripe Connect with direct charges. The offer owner remains the merchant of
   record and sees the payment in their connected Stripe account.
4. Model each turn as a complete proposal snapshot. Sending a proposal means the
   sender accepts it. The other party can accept that exact version or replace it
   with a counterproposal.
5. Put one strongly consistent `HaggleSession` Durable Object behind every
   session. Use hibernatable WebSockets for live updates and an outbox or queue for
   notifications, projections, and Stripe work.
6. Keep offers as aggregates inside the owner's Organisation Durable Object. Make
   `offer_id` a self-routing public identifier that carries a non-secret encoded
   organisation route plus a random offer token. Base offer, origin, ownership,
   policy, and active-state decisions then need no KV, registry, or extra DO hop.
7. Render the negotiation UI in a cross-origin iframe. Keep the launcher small and
   isolated on the merchant page, then bootstrap the iframe with a short-lived,
   origin-bound grant.
8. Support one currency and one recurring cadence per offer in the first release.
   Use integer minor units throughout. Add metered overage contracts later.
9. Do not use personal behaviour, inferred willingness to pay, protected traits,
   location, device, or browsing history to set negotiation limits. The merchant's
   offer policy applies consistently to every customer.
10. Make the final deal manifest available to the merchant's provisioning system.
    Stripe can collect money, but it cannot by itself enforce every negotiated
    feature, quota, support term, or usage allowance.

## What to borrow from SearchCrucible

| Existing pattern                                     | Lets Haggle use                                                       |
| ---------------------------------------------------- | --------------------------------------------------------------------- |
| Astro SSR dashboard, React islands, Clerk            | Owner dashboard and authenticated live session view                   |
| Worker boundary in front of stateful Durable Objects | Authentication, authorization, Turnstile, Stripe, and webhook ingress |
| Event-sourced state with exact query snapshots       | Negotiation ledger, deterministic acceptance, reconnect-safe UI       |
| Hibernatable WebSockets                              | Two-party session presence and live proposal updates                  |
| Event-sourced Workspace and Organisation DOs         | Organisation-owned offers plus separate HaggleSession DOs             |
| Exact, fail-closed origin checks                     | Embed bootstrap and session-request gate                              |
| External effects outside the Durable Object          | Email, owner notification, and Stripe integration calls               |

This is a hackathon project, so reuse is the implementation strategy, not merely
architectural inspiration. Start by copying the SearchCrucible cloud application
into a separate repository and keep its hybrid Cargo and npm workspaces working.
Carve away the RAG product after the copied build is green. Preserve the tested
Rust event-sourcing kernel, Worker control plane, Clerk auth service, Astro custom
islands, query and realtime clients, widget build and Turnstile gate, Stripe HTTP
client, webhook verifier, security headers, and feedback components.

Do not begin with a greenfield rewrite or a repository-wide rename. First make one
end-to-end haggle work using the copied foundations. Then remove dead product
surface and rename what remains. See [BOOTSTRAP_PLAN.md](BOOTSTRAP_PLAN.md).

## Documentation map

- [MANUAL_SETUP.md](MANUAL_SETUP.md) is the operational checklist for Clerk,
  Cloudflare, Turnstile, email, Stripe test mode, deployment, and sandbox
  acceptance.
- [ARCHITECTURE.md](ARCHITECTURE.md) describes components, trust boundaries,
  storage, and end-to-end flows.
- [EVENT_SOURCING_FLOWS.md](EVENT_SOURCING_FLOWS.md) maps every required action to
  its command, event, projection, effect, and integration-result command.
- [SESSION_PROTOCOL.md](SESSION_PROTOCOL.md) defines turns, proposals,
  acceptance, concurrency, and the Durable Object state machine.
- [STRIPE_INTEGRATION.md](STRIPE_INTEGRATION.md) covers Stripe App OAuth, catalog
  import, custom Checkout, and merchant-owned payment handoff.
- [SECURITY_AND_ABUSE.md](SECURITY_AND_ABUSE.md) covers the embed handshake,
  identity, authorization, rate limits, privacy, and threat model.
- [PRODUCT_EXPERIENCE.md](PRODUCT_EXPERIENCE.md) covers how customers may feel,
  product principles, visual direction, and accessibility.
- [UI_SCREEN_PLAN.md](UI_SCREEN_PLAN.md) defines owner and customer screens, the
  Deal Spine interface signature, island boundaries, and purpose-built read
  models.
- [RISKS_AND_EDGE_CASES.md](RISKS_AND_EDGE_CASES.md) is the risk register and
  unusual-case checklist.
- [MVP_PLAN.md](MVP_PLAN.md) defines the hackathon vertical slice, build order,
  demo bar, and go or no-go gates.
- [LOCAL_DEMO_PLAN.md](LOCAL_DEMO_PLAN.md) defines the secretless local judge
  journey, merchant storefront, external simulators, seed, and parity with the
  live product.
- [BOOTSTRAP_PLAN.md](BOOTSTRAP_PLAN.md) maps SearchCrucible source packages to
  their Lets Haggle roles and defines the copy-and-carve order.

## Explicit non-goals for the first release

- Autonomous AI negotiation or willingness-to-pay scoring
- Secret discounts based on customer identity or behaviour
- Auctions or multiple customers competing for one offer
- Team ownership or collaborative seller negotiation
- Existing subscription upgrades, downgrades, or prorations
- Physical inventory, delivery, shipping, or returns
- Multi-currency baskets
- Free-form chat, file attachments, voice, or video
- Lets Haggle acting as merchant of record

## Decisions to settle during the build

The hackathon assumes a solo or owner-operated B2B SaaS and does not wait on market
research. These choices can be resolved while the vertical slice is working:

1. Does "removing a product" change only billing, or must it alter application
   entitlements immediately after payment?
2. Will Lets Haggle eventually charge merchants a SaaS fee, take an application
   fee from each transaction, or both? The demo uses no platform fee.
3. What response expectation should the seeded owner offer show when the owner is
   offline?
4. Should the owner be able to pre-authorize automatic acceptance rules after the
   hackathon, or must a human approve every counteroffer?
