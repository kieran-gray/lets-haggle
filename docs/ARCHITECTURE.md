# Architecture

## Architectural intent

Lets Haggle is a coordination product. Base offers, ownership, origin policy,
current proposals, and acceptance require strong consistency. Offers therefore
live as aggregates inside the existing Organisation Durable Object. There is no
published KV copy, offer registry, or separate Offer DO.

Haggle sessions remain separate Durable Objects. Their two-party WebSockets,
proposal churn, expiry alarms, and Checkout preparation should not wake or
serialize the owner's whole organisation.

The architecture copies SearchCrucible's deployed cloud shape and removes the RAG
bounded contexts:

- Astro SSR and React islands render the Clerk-authenticated owner dashboard.
- A Rust Worker is the authenticated HTTP and WebSocket control plane.
- Event-sourced Durable Objects store and decide.
- Hibernatable WebSockets publish sanitized query snapshots.
- Durable Object alarms run projectors before process-manager effects.
- Queues carry retryable email, notification, and Stripe integration work.
- External calls happen in Workers, never while a Durable Object is deciding.

This preserves SearchCrucible's
[cloud web](../architecture/cloud-web.md),
[control plane](../architecture/cloud-worker.md),
[style guide](../architecture/STYLE_GUIDE.md), and
[widget](../architecture/cloud-widget.md) conventions. The hackathon should spend
its novelty budget on the negotiation experience, not on replacing tested
infrastructure.

## Why offers belong in the Organisation DO

The combined boundary is better for the expected size and throughput:

- owner authorization, Stripe connection, offer creation, offer listing, and
  activation share one transaction boundary
- updating an offer and authorizing a new session are serialized by one object
- the owner inbox can reference offers without cross-DO repair
- the copied Organisation event store, projectors, authorization, WebSockets, and
  process manager are reused directly
- one fewer DO class, binding, schema, client, and failure boundary must be built
  for the hackathon

A separate Offer DO would earn its place if one merchant produced enough public
offer traffic to make its Organisation DO a hot shard, if offers needed independent
regional placement or retention, or if teams needed isolated offer ownership.
None applies to the hackathon.

Co-location does not merge the domain models. Each offer remains its own aggregate
with its own ID, version, commands, events, and reconstructed state inside the
Organisation DO. Its events feed purpose-built screen projections rather than one
generic offer record. Keep Worker clients addressed in offer language and keep the
public identifier versioned. That leaves a clean extraction seam if request
queueing, storage growth, or an ownership requirement later justifies a dedicated
Offer DO.

## Copied deployables

| Lets Haggle role             | SearchCrucible source      | Initial change                                                                                                                 |
| ---------------------------- | -------------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| `apps/cloud/web`             | Astro cloud dashboard      | Remove RAG pages, retain Clerk, islands, API facade, query cache, realtime, feedback, layout, and security headers             |
| `apps/cloud/worker`          | Rust control plane         | Add offer aggregates to Organisation, replace workspace product state with a haggle-session slice, and retain the CQRS runtime |
| `apps/cloud/widget`          | Ask widget Worker          | Retain loader, build, Turnstile, origin checks, tests, and theming; replace the answer panel with the centered haggle dialog   |
| `apps/cloud/workflows`       | Queue consumers            | Reduce to customer resume email, owner notification, Nango-proxied Stripe Checkout, and catalog synchronization                |
| `services/auth-service`      | Clerk JWT verifier         | Reuse without changing its responsibility                                                                                      |
| `packages/cloud-core`        | Wire contracts             | Replace RAG commands and queries with offer and session contracts after the copied baseline builds                             |
| `packages/event-sourcing-rs` | wasm event-sourcing kernel | Reuse unchanged                                                                                                                |
| `packages/workers-shared`    | Worker clients             | Retain auth, Durable Object, CORS, and HTTP foundations; add focused Nango and Stripe proxy clients                            |

The root remains a hybrid Cargo and npm monorepo during the hackathon. The custom
island system is retained because it is already integrated and tested.
[BOOTSTRAP_PLAN.md](BOOTSTRAP_PLAN.md) defines the pruning order.
[EVENT_SOURCING_FLOWS.md](EVENT_SOURCING_FLOWS.md) defines the complete command,
event, projection, effect, and callback catalog.
[UI_SCREEN_PLAN.md](UI_SCREEN_PLAN.md) defines the island and read-model boundaries
that those projectors serve.

## Runtime topology

```mermaid
flowchart TD
    C[Customer on merchant site]
    O[Offer owner]
    WIDGET[Widget Worker and centered dialog]
    WEB[Astro dashboard Worker]
    API[Rust control-plane Worker]
    ORG[Organisation Durable Object<br/>accounts, offers, owner inbox]
    SESSION[HaggleSession Durable Object]
    Q{{Integration queues}}
    WF[Workflows Worker]
    AUTH[Clerk auth service]
    NANGO[Nango OAuth and proxy]
    STRIPE[Merchant Stripe account]
    MAIL[Email provider]

    C --> WIDGET
    WIDGET --> API
    O --> WEB
    WEB -->|BACKEND service binding| API
    API --> AUTH
    API --> ORG
    API --> SESSION
    API --> NANGO
    API -->|WebSocket proxy| ORG
    API -->|WebSocket proxy| SESSION
    ORG --> Q
    SESSION --> Q
    Q --> WF
    WF --> MAIL
    WF --> NANGO
    NANGO --> STRIPE
    WF -->|idempotent system command| ORG
    WF -->|idempotent system command| SESSION
```

## Strongly consistent boundaries

### Organisation Durable Object

Reuse the existing Organisation DO and strip its SearchCrucible plan and usage
bounded contexts. Retain its tested event store, projections, authorization,
realtime, schema gate, and process manager.

It owns:

- Clerk organization identity and creator membership
- Stripe App connection, verified merchant account reference, and authorization status
- Stripe catalog aggregate and bounded synchronized snapshot
- offer aggregates
- session-request aggregates that authorize and initialize Session DOs
- offer library, workbench, install, Stripe, catalog, notification, and public
  bootstrap read models
- active, paused, and retired offer state
- complete base product and price configuration
- customer-visible theme and content
- allowed origins
- server-only negotiation constraints
- terms version, currency, and billing mode
- actionable owner inbox summaries
- verified notification destinations and owner inbox
- hibernatable owner-dashboard query subscriptions

Every base-config write, origin policy projection, session authorization, pause,
and update goes to this object. A session receives an immutable snapshot only
after the Organisation DO has rechecked aggregate state and strongly authorized
it.

For the hackathon, use no offer cache. Judge traffic does not justify another state
path. A later short response cache may improve anonymous display reads, but it must
never authorize a session.

### HaggleSession Durable Object

One instance is addressed directly by a random `session_id`. It owns:

- the exact organisation offer snapshot and version authorized at request time
- the random customer participant identity and unverified contact address
- the owner user ID copied from the offer
- ordered proposal and agreement events
- current turn, session version, expiry, and Checkout state
- one-time resume-token hashes and scoped participant-token versions
- hibernatable customer and owner WebSocket connections

The snapshot is intentional. A base-offer update affects new requests immediately
but never rewrites a live negotiation. The owner can explicitly close an unsafe
session.

The Session DO never calls Turnstile, Clerk, Stripe, email, or a merchant webhook.
Those values are resolved at a Worker boundary and returned as commands.

## Data authority

| Data                                                    | Store                                    | Authority and consistency             |
| ------------------------------------------------------- | ---------------------------------------- | ------------------------------------- |
| Owner account, offers, allowed origins, and owner inbox | Organisation DO SQLite                   | Authoritative and strongly consistent |
| Live negotiation                                        | Session DO SQLite                        | Authoritative and serialized          |
| Notification and Stripe work                            | Queue plus process-manager effect ledger | At-least-once execution               |
| Clerk identity                                          | Clerk                                    | Authentication authority              |
| Payment and subscription status                         | Merchant Stripe account                  | Payment authority                     |
| Final commercial agreement                              | Session event stream plus terms hash     | Commercial audit record               |
| Stripe OAuth credentials                                | Nango                                    | Authorization authority               |

There is no offer KV and no central D1 projection in the hackathon path. DO-local
read models serve the dashboard and public configuration. Later cross-organisation
analytics can use an asynchronous analytical projection without becoming a domain
dependency.

## Self-routing `offer_id`

The public request begins with only `offer_id`, so that identifier must reveal how
to reach the correct Organisation DO without a lookup. Use a versioned, parseable
format:

```text
ofr_live.<base64url(clerk_organization_id)>.<base64url(128-bit offer token)>
ofr_test.<base64url(clerk_organization_id)>.<base64url(128-bit offer token)>
```

The organization route is public routing information, not a credential. The
random offer token prevents enumeration. The Worker:

1. validates prefix, segment count, encoding, and bounded length
2. decodes the Clerk organization ID
3. selects `ORGANISATION.get_by_name(organisation_id)`
4. derives the globally unique Offer aggregate UUID from the full `offer_id` under
   a fixed Offer namespace
5. asks the Organisation DO to load and validate that exact offer

Changing either segment only routes to a missing aggregate or another organization
that will not contain the derived offer ID. Authentication and origin checks remain
separate. A `session_id` similarly routes directly to a Session DO but authorizes
nothing.

The command processor mints `offer_id` before building `CreateOffer`, satisfying
the copied event-sourcing rule that creating commands carry their aggregate ID.

## Flow 1: create or update an offer

```mermaid
sequenceDiagram
    actor O as Owner
    participant W as Dashboard
    participant A as API Worker
    participant Auth as Auth service
    participant Org as Organisation DO

    O->>W: Save offer
    W->>A: Authenticated command
    A->>Auth: Verify Clerk token
    A->>Org: CreateOffer or UpdateOffer
    Org->>Org: Verify creator, validate domain, and commit events
    Org->>Org: Project offer list and detail read models
    Org-->>A: offer_id or no content
    A-->>W: Command result; realtime carries updated query snapshot
```

An update is immediately authoritative for the next domain decision. The DO-local
public projection catches up in the alarm, with no KV publish propagation state.
`active` remains an explicit domain state so an owner can draft, activate, pause,
and retire an offer.

## Flow 2: request and initialize a session

```mermaid
sequenceDiagram
    actor C as Customer
    participant H as Merchant host page
    participant E as Widget Worker
    participant T as Turnstile Siteverify
    participant A as API Worker
    participant Org as Organisation DO
    participant S as Session DO
    participant Q as Effect queue
    participant WF as Workflows Worker
    participant M as Email provider

    C->>H: Open Lets Haggle
    H->>E: Load dialog with offer_id
    E->>A: GetEmbedConfig with offer_id and browser Origin
    A->>A: Parse organisation route from offer_id
    A->>Org: GetPublicOffer with exact Origin
    Org->>Org: Read projected public config and origin policy
    Org-->>E: Public config, origin decision, and config version
    E->>E: Sign short-lived origin and version grant
    C->>E: Submit email and Turnstile token
    E->>T: Validate token, action, and hostname
    E->>A: RequestHaggleSession over trusted binding
    A->>Org: RequestHaggleSession command
    Org->>Org: Load current aggregates and commit HaggleSessionRequested
    Org-->>E: session_id
    E->>E: Issue scoped customer token after command success
    E-->>C: Show initializing session state
    Org->>S: InitializeHaggleSession process-manager effect
    S->>S: Commit active HaggleSessionInitialized
    S->>Org: ConfirmHaggleSessionInitialized effect
    S->>Q: SendCustomerSessionResume effect
    S->>Q: SendOwnerSessionNotification effect
    Q->>WF: Idempotent notification jobs
    WF->>M: Owner notification with authenticated dashboard route
    WF->>M: Customer one-time resume link
    WF->>S: RecordNotificationDeliveryAccepted or Failed
    C->>A: Join with scoped customer token
    A->>S: GetCustomerHaggle
    S-->>C: Active session with baseline owner proposal
```

The origin grant is short lived and bound to offer version. If the owner changes
or pauses the offer between dialog load and email submit, the strong
`RequestHaggleSession` command rejects the stale grant. Its processor loads the
authoritative Offer aggregate inside one Organisation DO turn. Stripe selections
were already resolved into that versioned Offer snapshot by its command processor.
The resulting `HaggleSessionRequested` event is the linearization point and
contains the exact frozen snapshot.

The event belongs to a short-lived SessionRequest aggregate, not the Offer
aggregate. Its process-manager effect initializes the Session DO with a stable
idempotency key. The owner inbox can show `initializing` from the request event,
but external notification waits until `HaggleSessionInitialized` exists. That
event starts the session on the customer's turn, so both participants can
negotiate immediately. The owner can then open the Clerk-protected route. Any
masked address is labelled as customer supplied and unverified.

The customer email is not an authentication factor in the MVP. The initial widget
receives a scoped participant token after the strong request succeeds. The emailed
link is a single-use resume credential that can rotate and replace that token on a
first-party route, but consuming it is not required to activate the session.

## Flow 3: negotiate

1. The API authenticates the owner through Clerk or the customer through a scoped
   participant token.
2. It upgrades the request into the Session DO's hibernatable WebSocket.
3. The DO stores role, participant ID, token version, and connection ID in the
   WebSocket attachment.
4. Commands include `expected_session_version` and the proposal version they act
   on.
5. The DO serializes the command, persists events, runs its DO-local projector,
   and publishes a sanitized snapshot to both parties.
6. The process manager schedules the recipient's offline notification.

Browser messages contain query snapshots and command results, never raw events or
private negotiation constraints. Reconnect resubscribes and receives current
state, matching the tested SearchCrucible realtime contract.

## Flow 4: agree and create Checkout

```mermaid
sequenceDiagram
    actor C as Customer
    participant A as API Worker
    participant S as Session DO
    participant Q as Effect queue
    participant WF as Workflows Worker
    participant N as Nango proxy
    participant ST as Merchant Stripe account

    C->>A: Accept exact proposal version
    A->>S: AcceptProposal command
    S->>S: Commit ProposalAccepted, AgreementReached, and CheckoutRequested
    S->>Q: PrepareStripeCheckout effect
    Q->>WF: At-least-once delivery
    WF->>S: Resolve current internal Stripe connection
    WF->>N: Form-encoded Checkout with forwarded idempotency key
    N->>ST: Create Checkout with merchant OAuth credential
    ST-->>WF: Checkout URL and session ID
    WF->>S: RecordCheckoutPrepared system command
    S-->>C: Checkout ready snapshot
    C->>ST: Open Stripe-hosted Checkout
    ST-->>C: Return to merchant-configured route
    ST->>ST: Merchant owns payment events and fulfilment
```

The copied Workspace process-manager ledger and queue senders are reused in the
new Session slice. Stripe idempotency is derived from the verified merchant
account, session ID, agreement version, and attempt. Before the POST, Workflows
resolves the current Nango binding and proves it still points at the account frozen
in the agreement. The Session DO deduplicates the Checkout result command. Queue
consumers report resolved outcomes as commands and never enqueue the next domain
step directly. Lets Haggle has no payment completion callback or `paid` state.

## Authorization matrix

| Action                    | Customer                       | Offer creator               | System integration           |
| ------------------------- | ------------------------------ | --------------------------- | ---------------------------- |
| Read public offer summary | Exact allowed origin           | Yes                         | Yes                          |
| Update or activate offer  | No                             | Clerk plus exact creator ID | No                           |
| Request session           | Origin grant, Turnstile, email | No need                     | No                           |
| Join session              | Scoped participant token       | Clerk plus exact creator ID | Internal signed context      |
| Counter current proposal  | On customer turn               | On owner turn               | Only pre-authorized baseline |
| Accept current proposal   | On customer turn               | On owner turn               | No                           |
| Close or decline          | Own role rules                 | Yes                         | Expiry only                  |
| Prepare Checkout          | No direct call                 | No direct call              | Frozen agreement only        |
| Retrieve agreement        | No                             | Scoped merchant credential  | Internal support only        |

Server-side authorization is load-bearing. Hiding an owner control in React is not
authorization.

## Realtime and offline behavior

- Organisation WebSockets keep the offer editor and owner inbox live.
- Session WebSockets coordinate the two negotiation participants.
- Reconnect fetches a full current snapshot and never replays events into the
  browser.
- Hibernatable attachments contain only the role, participant ID, and token version
  needed after the object wakes.
- Each command has an idempotency key. Duplicate sends after reconnect return the
  prior result or current snapshot.
- Conditional polling uses read-model versions when a socket is unavailable.
- Presence is advisory and never proves that someone saw or accepted an offer.

Cloudflare recommends the hibernation API for Durable Object WebSockets because
connections survive while the object sleeps. See
[Cloudflare's WebSocket guidance](https://developers.cloudflare.com/durable-objects/best-practices/websockets/).

## Side-effect discipline

Organisation and Session DO alarms keep the copied SearchCrucible order:

1. scheduler and expiry housekeeping
2. sync SQL projectors
3. exact realtime snapshot or stale publication
4. process-manager effect dispatch
5. follow-up alarm when an effect records new events

The process manager may send queue messages through its tested effect ledger.
External network work happens in the stripped Workflows Worker:

- customer resume and turn email delivery
- initial owner session notification
- Stripe catalog reads and Checkout creation

Turnstile and Clerk remain ingress concerns because the request needs their
resolved result before a domain command can be accepted.

## Hackathon observability

Instrument only what helps the demo and debugging:

- organisation offer-read and origin-decision latency
- email submit to active Session DO initialization
- Session DO initialization to both notification deliveries
- command to synchronized snapshot on both clients
- second-party acceptance to Checkout-ready URL
- Checkout preparation latency and attention reason
- queue age and retry count by effect type
- structured command rejection codes without tokens or full emails

Keep a debug page behind Clerk that shows offer version, session version, current
turn, last effect, Checkout state, connection state, and catalog freshness. This
is more valuable during a hackathon than a broad analytics system.
