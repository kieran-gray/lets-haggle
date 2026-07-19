# Lets Haggle

Lets Haggle is an embeddable negotiation layer for solopreneurs selling software
and digital services. A customer and an owner exchange complete proposals in
realtime, agree one exact version, then continue to Stripe-hosted Checkout or the
owner's own payment flow.

People make the decisions. Lets Haggle gives them a structured way to change a
package, quantity, or price without losing track of whose turn it is or what was
actually agreed.

## Why I built it

I am building Lets Haggle for other solopreneurs. Working alone gives us a kind
of flexibility that bigger companies rarely have. There is no team payroll to
protect and nobody else has to approve the price, so we can take a chance when
the right customer does not fit a neat pricing tier.

They might need fewer seats to begin with, one feature from a higher plan, or a
smaller first payment. If their proposal still makes sense, we can accommodate
them rather than lose an otherwise good customer. I think that freedom is one of
the best parts of running a business alone.

Pricing pages make that difficult. You cannot publish a tier for every possible
combination, but a contact form turns a small adjustment into a sales process. I
built Lets Haggle to give the customer a structured, and live, way to ask. The owner can
accept, counter, or decline the complete proposal. The customer never sees the
owner's private limits, and the final agreement stays clear.

## What it does

An owner connects an existing Stripe account, imports Products and Prices, and
decides which parts of an offer may be negotiated. The offer can then be embedded
on the merchant's site.

A customer opens the offer, enters a contact email, and proposes a complete
package. Each counter replaces the previous proposal rather than editing it in
place. When one participant accepts the other participant's exact proposal, the
server freezes the agreement and prepares Checkout from that agreement alone.

The owner gets:

- a Stripe-backed offer editor with explicit negotiation bounds
- a live inbox of active Haggles
- accept, counter, and decline controls
- a sealed agreement record and merchant-scoped agreement API

The customer gets:

- an embedded offer and negotiation dialog
- live turns with reconnect and an emailed resume link
- a clear comparison between the current offer and counterproposal
- Checkout for the exact package both sides accepted

## How I built it with Codex

This was a three-day hackathon build. I used Codex throughout, but gave each
session a clear job.

| Stage    | How I used Codex                                                                                                                                                                                                                                                                                     |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Planning | I gave Codex a brief covering what I wanted to build, why I wanted it, the hard product constraints, and the time available. I also gave it SearchCrucible, another project I wrote, as the reference architecture.                                                                                  |
| Day 1    | After reviewing the plan, I started one main implementation session using GPT-5.6-sol with xhigh reasoning. Codex implemented almost the whole vertical slice in that session. The Stripe boundaries used mocks so the product flow could be completed without waiting on external integration work. |
| Day 2    | I used a dedicated session to replace those mocks with a new Stripe App. Nango handles OAuth and proxies authenticated Product, Price, account, and Checkout calls to Stripe.                                                                                                                        |
| Day 3    | Codex helped add the deterministic demo mode and remove leftover complexity. I then concentrated on manual testing, deploying the cloud app, and making the customer and owner journeys obvious without narration.                                                                                   |

In the planning session, I asked Codex to map every feature slice as a command,
domain event, projection, external effect, and integration-result command. The
result is
[EVENT_SOURCING_FLOWS.md](docs/EVENT_SOURCING_FLOWS.md).

This planning pass was quick. Each slice had a small, explicit contract and could
be built and tested on its own. The flows gave Codex the business rules without
asking it to infer them from a collection of screens, and I could review the
important decisions before implementation began.

The Day 1 result was close to a one-shot. I intentionally left Stripe mocked so
that session could stay focused on the product and domain model. The second
session then concentrated on OAuth, catalog synchronization, account binding, and
Checkout idempotency without reopening the negotiation design.

## Why Durable Objects

The architecture came from patterns I had already used in SearchCrucible: CQRS
and event sourcing on Cloudflare Durable Objects.

Each negotiation has one `HaggleSession` Durable Object. That makes the session:

- global, because both participants reach the same object by session ID
- live, because the object owns the hibernatable WebSocket connections
- serialized, because decisions for that session commit against one ordered
  event stream
- straightforward to run, because state, compute, alarms, and realtime
  coordination share the Cloudflare deployment model

Offers live in an Organisation Durable Object. A session freezes the authorized
offer version when it starts, so a later offer edit cannot silently change an
active negotiation.

The execution model is deliberately repetitive:

```mermaid
flowchart LR
    A[Command] --> B[Aggregate decision]
    B --> C[(Committed events)]
    C --> D[Read model]
    D --> E[Realtime snapshot]
    C --> F[Persisted effect]
    F --> G[Queue or workflow]
    G --> H[Email, Nango, or Stripe]
    H --> I[Result command]
    I --> B
```

Projectors only build read models. Calls to email, Nango, Stripe, queues, or
another Durable Object happen through persisted effects after the deciding event
has committed. The external result returns as another command, which keeps
retries and failures visible in the event stream.

## Correctness boundaries

Negotiation and payment code has a few rules that are easy to miss in a quick
demo:

- Every turn is a complete proposal snapshot.
- Acceptance names the exact proposal version and terms hash.
- Money uses checked integer minor units and server-computed totals.
- Public offer and session IDs are routing information, not authorization.
- Customers use scoped participant tokens. Owners use Clerk organisation
  membership and creator authorization.
- Checkout is created only from the frozen server agreement.
- Lets Haggle stops at Checkout ready or merchant handoff. The merchant owns
  payment state, receipts, fulfilment, refunds, and disputes.

## Run the deterministic demo

The demo requires Node.js 22 and npm 10 or newer. It does not need an `.env`,
`.dev.vars`, Clerk account, Stripe account, Nango account, or Cloudflare
credentials.

```sh
npm ci
npm run demo
```

The first start builds the Rust Workers, owner app, and widget, then seeds the
real local command, event, projection, queue, and Checkout paths. Wait for
`Ready for the judges`, then open:

- **Tab 1 · Customer store:** [http://localhost:8790](http://localhost:8790)
- **Tab 2 · Owner desk:**
  [http://localhost:4321/demo/scenario/ready](http://localhost:4321/demo/scenario/ready)
- Demo inbox: [http://localhost:8790/mail](http://localhost:8790/mail)
- First-run Stripe setup:
  [http://localhost:4321/demo/scenario/setup](http://localhost:4321/demo/scenario/setup)

Open the Customer store and Owner desk in separate tabs before starting, and
keep both tabs open. The full demo is a live two-party haggle: make the customer
proposal in Tab 1, answer it as the owner in Tab 2, then return to Tab 1.

The owner desk starts with three active Stripe-backed offers, a customer counter
awaiting the owner, and a sealed example with Checkout ready.

To run the complete manual path:

1. In the customer store, select **Annual creative partnership** and press
   **Haggle with me**.
2. Enter any valid demo email, open the negotiation, add the optional priority
   item or adjust an allowed amount, and send the complete counteroffer.
3. Switch to the already-open owner desk, choose the new **Your turn** Haggle,
   then counter or accept it.
4. Return to the still-open customer dialog. The owner decision arrives through
   the real realtime transport. Accept the exact proposal.
5. Open the local Stripe Checkout mirror and compare its lines with the frozen
   agreement. The mirror never claims that payment succeeded.

Use the **First-run Stripe setup** link to rehearse the blocking setup flow and
the local Stripe App OAuth permission screen. Use **Demo inbox** to inspect
notification delivery. Press `Ctrl+C` when finished. Local state is ephemeral, so
the next run starts clean.

The demo runs the real product components and simulates external services only at
their boundaries. It does not make remote Stripe, Nango, Clerk, Turnstile, or
email calls.

## Stack

- Rust compiled to WebAssembly for the control plane and workflow Workers
- Cloudflare Durable Objects, D1, Queues, alarms, and hibernatable WebSockets
- Astro owner desk with the project's custom React island system
- TypeScript customer widget embedded from a separate Worker
- Clerk for owner identity and Cloudflare Turnstile for public entry
- Nango OAuth and proxying for the Stripe App integration
- Stripe Products, Prices, and Checkout in the merchant's account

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

## Design and implementation docs

- [Product scope and decisions](docs/README.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Command, event, and effect flows](docs/EVENT_SOURCING_FLOWS.md)
- [Negotiation protocol](docs/SESSION_PROTOCOL.md)
- [Stripe integration](docs/STRIPE_INTEGRATION.md)
- [Security and abuse model](docs/SECURITY_AND_ABUSE.md)
- [Product experience](docs/PRODUCT_EXPERIENCE.md)
- [Hackathon plan and progress](docs/MVP_PLAN.md)
