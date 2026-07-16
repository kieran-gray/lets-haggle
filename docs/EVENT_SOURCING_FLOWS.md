# Event-sourcing flows

## Purpose

This document turns every required Lets Haggle action into the physical CQRS and
event-sourcing flow used by SearchCrucible. It follows the existing
[style guide](../architecture/STYLE_GUIDE.md),
[control-plane architecture](../architecture/cloud-worker.md), and
[data-flow rules](../architecture/DATA_FLOW.md).

The central rule is:

> A Durable Object stores and decides. Its alarm projects committed events before
> its process manager dispatches external effects. A Worker performs external I/O
> and reports the resolved result with another command.

This replaces any design in which an HTTP handler commits Organisation state and
then directly creates a Session DO, sends email, or calls Stripe. Those are
event-driven effects.

## The copied execution model

```mermaid
flowchart LR
    A[Actor or verified webhook]
    I[Ingress Worker]
    W[ApiCommand wire DTO]
    P[Command processor]
    D[Pure domain command]
    E[(Committed event stream)]
    R[(DO-local read models)]
    WS[Realtime snapshots]
    PM[(Effect ledger)]
    X[Effect executor]
    Q{{Queue}}
    TD[Target DO command]
    WF[Workflows Worker]
    EXT[External service]
    C[Resolved result command]

    A --> I
    I --> W
    W --> P
    P --> D
    D --> E
    E -->|DO alarm: first| R
    R --> WS
    E -->|DO alarm: second| PM
    PM --> X
    X --> Q
    X --> TD
    Q --> WF
    WF --> EXT
    WF --> C
    TD --> P
    C --> P
```

The implementation keeps the SearchCrucible two-command boundary:

- `*ApiCommand` types in `cloud-core` are serde wire contracts and carry DO
  routing metadata.
- Domain commands live beside their aggregates and contain the already-minted
  aggregate ID.
- A command processor is the only layer that converts between them. It resolves
  clocks, IDs, encryption, and strongly consistent local aggregate dependencies,
  then calls the pure aggregate.
- A successful command returns an ID or no content. Updated state arrives through
  a query or realtime snapshot.
- Events are immutable past-tense facts. Browser clients never receive them.
- Projectors only build query models. They never send email, call Stripe, create
  another DO, or enqueue work.
- Process-manager effects are stored in the copied effect ledger before dispatch.
  Each carries a stable idempotency key derived from aggregate ID, global event
  sequence, and effect discriminator.
- Queue consumers never enqueue the next domain step directly. They report an
  outcome command to a DO, whose resulting event may cause another effect.

## Aggregate and routing map

### Organisation Durable Object

One Organisation DO contains several independent aggregates. Co-location is a
transaction and serialization choice, not an aggregate merge.

| Aggregate          | ID                                                                | Responsibility                                                                          |
| ------------------ | ----------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| `Organisation`     | Clerk organization ID                                             | Creator access, account status, verified owner notification destination                 |
| `StripeConnection` | UUIDv5 of organization ID under a Stripe-connection namespace     | Connected account reference, mode, capabilities, requirements, deauthorization          |
| `StripeCatalog`    | UUIDv5 of organization ID under a catalog namespace               | Bounded synchronized Product and Price snapshots plus sync lifecycle                    |
| `Offer`            | UUIDv5 of the complete public `offer_id` under an Offer namespace | Draft configuration, items, policy, allowed origins, terms, active lifecycle            |
| `SessionRequest`   | UUIDv5 of `session_id` under a Session-request namespace          | Strong authorization snapshot, initialization status, and monotonic owner-inbox summary |

The `SessionRequest` aggregate is deliberately separate from `Offer` while living
in the same DO. Its processor loads the authoritative Offer and other required
local aggregates, then creates one request stream. This serializes request
authorization against Offer updates without adding one session event to a
long-lived Offer stream.

### HaggleSession Durable Object

Each Session DO contains one `HaggleSession` aggregate addressed by the random
public `session_id`. It owns the unverified customer contact address, resume
credentials, ordered proposal versions, turns, agreement, Checkout, payment,
fulfillment status, expiry, and participant token versions.

The Session DO is the only authority for negotiation. The Organisation owner inbox
is an asynchronous summary projection and cannot accept, counter, close, or create
Checkout.

### Stripe route registry

Stripe Connect webhooks for Product, Price, and Account objects contain a connected
account ID but not a Lets Haggle `offer_id`. A future integration registry can use
a narrow plain-SQL Durable Object mapping:

```text
stripe_connected_account_id -> clerk_organization_id
```

This is an integration router, not offer state and not a source of commercial
truth. `StripeOnboardingPrepared` produces a `RegisterStripeAccountRoute` effect. A
missing route makes the webhook retryable. Checkout and payment objects also carry
`session_id` and `agreement_version` metadata, so those events route directly to a
Session DO and are still checked against its stored connected account.

## Strong consistency and projection lag

Offer read models are DO-local and normally catch up on the next zero-delay alarm.
They can still lag the event stream briefly. The product must not mistake a fresh
projection for the authorization boundary.

- Public config is a query over the projected public Offer model.
- The embed gateway signs a short-lived grant containing `offer_id`, normalized
  origin, config version, nonce, and expiry.
- `RequestHaggleSession` loads the Offer aggregate from its event stream and checks
  the current active state, config version, exact origin, creator access, Stripe
  readiness, and catalog compatibility again.
- The `HaggleSessionRequested` event contains the complete immutable snapshot that
  was authorized.

Therefore a stale public display can be refreshed, but it can never authorize a
session from paused or replaced terms. This is the strong-consistency property
that KV publication could not provide.

## Action registry

The following table is the implementation checklist. Detailed flows follow it.

| Required action                                              | Deciding aggregate                  | Command                                                                    | Event or events                                                | External effect                                                           |
| ------------------------------------------------------------ | ----------------------------------- | -------------------------------------------------------------------------- | -------------------------------------------------------------- | ------------------------------------------------------------------------- |
| Register owner account                                       | `Organisation`                      | `RegisterOrganisation`                                                     | `OrganisationRegistered`                                       | None                                                                      |
| Change owner notification preference                         | `Organisation`                      | `UpdateNotificationPreferences`                                            | `NotificationPreferencesUpdated`                               | None for a Clerk-verified destination                                     |
| Begin Stripe connection                                      | `StripeConnection`                  | `RequestStripeOnboarding`                                                  | `StripeOnboardingRequested`                                    | `PrepareStripeOnboarding`                                                 |
| Record prepared Stripe onboarding                            | `StripeConnection`                  | `RecordStripeOnboardingPrepared`                                           | `StripeOnboardingPrepared`                                     | `RegisterStripeAccountRoute`                                              |
| Record Stripe account webhook                                | `StripeConnection`                  | `RecordStripeAccountStatus`                                                | `StripeAccountStatusChanged` or `StripeConnectionDeauthorized` | Optionally `RequestStripeCatalogSync` as an internal command effect       |
| Synchronize Stripe catalog                                   | `StripeCatalog`                     | `RequestStripeCatalogSync`                                                 | `StripeCatalogSyncRequested`                                   | `SynchronizeStripeCatalog`                                                |
| Record synchronized catalog                                  | `StripeCatalog`                     | `RecordStripeCatalogSyncCompleted`                                         | `StripeCatalogSynchronized`                                    | None                                                                      |
| Mark catalog integration attention                           | `StripeCatalog`                     | `RecordStripeCatalogSyncAttention`                                         | `StripeCatalogSyncAttentionRequired`                           | None                                                                      |
| Create offer                                                 | `Offer`                             | `CreateOffer`                                                              | `OfferCreated`                                                 | None                                                                      |
| Edit products, prices, policy, terms, appearance, or origins | `Offer`                             | `UpdateOfferConfiguration`                                                 | `OfferConfigurationUpdated`                                    | None                                                                      |
| Activate or resume offer                                     | `Offer`                             | `ActivateOffer`                                                            | `OfferActivated`                                               | None                                                                      |
| Pause offer                                                  | `Offer`                             | `PauseOffer`                                                               | `OfferPaused`                                                  | None                                                                      |
| Retire offer                                                 | `Offer`                             | `RetireOffer`                                                              | `OfferRetired`                                                 | None                                                                      |
| Read public config and issue origin grant                    | None                                | Query plus gateway signing                                                 | None                                                           | None                                                                      |
| Submit email and Turnstile proof                             | `SessionRequest` in Organisation DO | `RequestHaggleSession`                                                     | `HaggleSessionRequested`                                       | `InitializeHaggleSession`                                                 |
| Initialize active Session DO                                 | `HaggleSession`                     | `InitializeHaggleSession`                                                  | `HaggleSessionInitialized`                                     | Customer resume email, owner notification, and Organisation confirmation  |
| Confirm Session DO initialization                            | `SessionRequest`                    | `ConfirmHaggleSessionInitialized`                                          | `HaggleSessionInitializationConfirmed`                         | None                                                                      |
| Record notification outcome                                  | `HaggleSession`                     | `RecordNotificationDeliveryAccepted` or `RecordNotificationDeliveryFailed` | `NotificationDeliveryAccepted` or `NotificationDeliveryFailed` | None                                                                      |
| Send another customer resume link                            | `HaggleSession`                     | `RequestCustomerResumeLink`                                                | `CustomerResumeLinkRequested`                                  | `SendCustomerSessionResume`                                               |
| Resume from customer email link                              | `HaggleSession`                     | `ResumeCustomerSession`                                                    | `CustomerSessionResumed`                                       | None                                                                      |
| Join or reconnect                                            | None                                | Authenticated query or WebSocket upgrade                                   | None                                                           | None                                                                      |
| Counteroffer                                                 | `HaggleSession`                     | `MakeCounterProposal`                                                      | `CounterProposalMade`                                          | Recipient notification and owner-inbox summary                            |
| Accept current proposal                                      | `HaggleSession`                     | `AcceptProposal`                                                           | `ProposalAccepted`, `AgreementReached`, `CheckoutRequested`    | Checkout job, agreement notification, and owner-inbox summary             |
| Decline                                                      | `HaggleSession`                     | `DeclineHaggleSession`                                                     | `HaggleSessionDeclined`                                        | Recipient notification and owner-inbox summary                            |
| Owner closes session                                         | `HaggleSession`                     | `CloseHaggleSession`                                                       | `HaggleSessionClosed`                                          | Recipient notification, optional Checkout expiry, and owner-inbox summary |
| Session deadline passes                                      | `HaggleSession`                     | `ExpireHaggleSession`                                                      | `HaggleSessionExpired`                                         | Optional notification, Checkout expiry, and owner-inbox summary           |
| Record Checkout creation                                     | `HaggleSession`                     | `RecordCheckoutPrepared`                                                   | `CheckoutPrepared`                                             | Customer notification and owner-inbox summary                             |
| Record Checkout integration problem                          | `HaggleSession`                     | `RecordCheckoutAttention`                                                  | `CheckoutAttentionRequired`                                    | Owner notification and owner-inbox summary                                |
| Regenerate expired Checkout                                  | `HaggleSession`                     | `RequestCheckoutRegeneration`                                              | `CheckoutRegenerationRequested`, `CheckoutRequested`           | Checkout job                                                              |
| Retrieve accepted agreement                                  | None                                | Authenticated query                                                        | None                                                           | None                                                                      |
| Mirror session state into owner inbox                        | `SessionRequest`                    | `RecordHaggleSessionSummary`                                               | `HaggleSessionSummaryRecorded`                                 | None                                                                      |

## Account and Stripe actions

### 1. Register the owner account

```text
Clerk-authenticated onboarding
  -> RegisterOrganisation ApiCommand
  -> OrganisationCommand::RegisterOrganisation
  -> OrganisationRegistered
  -> organisation projector
  -> Organisation dashboard snapshot
```

The event stores the Clerk organization ID and the creating Clerk user ID. Owner
commands require both values to match the authenticated principal. A Clerk
membership webhook is signature-verified at ingress and becomes a resolved
`RecordOwnerAccessStatus` command. `OwnerAccessSuspended` immediately blocks new
offer activation and session authorization when those processors load the
Organisation aggregate.

### 2. Update notification preferences

```text
UpdateNotificationPreferences
  -> NotificationPreferencesUpdated
  -> notification-preferences projector
  -> owner settings snapshot
```

The MVP uses the creator's Clerk-verified email. If arbitrary destinations are
added later, requesting and proving that destination becomes its own
command-event-effect sequence. A raw unverified address must never become an owner
notification target.

### 3. Begin Stripe onboarding

```mermaid
sequenceDiagram
    actor O as Owner
    participant W as Dashboard Worker
    participant Org as Organisation DO
    participant Q as Commerce queue
    participant WF as Workflows Worker
    participant ST as Stripe Connect
    participant RR as Stripe route registry

    O->>W: Connect Stripe
    W->>Org: RequestStripeOnboarding
    Org->>Org: StripeOnboardingRequested
    Org->>Q: PrepareStripeOnboarding effect
    Q->>WF: StripeOnboardingJob
    WF->>ST: Idempotently create or reuse account and Account Link
    WF->>Org: RecordStripeOnboardingPrepared
    Org->>Org: StripeOnboardingPrepared
    Org->>RR: RegisterStripeAccountRoute effect
    Org-->>W: Realtime onboarding-ready snapshot
    O->>W: Open onboarding
    W->>W: Decrypt short-lived Account Link and redirect
```

The Account Link is stored only as ciphertext with an expiry. Plaintext never
appears in an event, read model, log, or browser query payload. The authenticated
dashboard route decrypts and redirects. Repeating the same onboarding attempt uses
the same internal and Stripe idempotency keys. An expired link requires a new
`RequestStripeOnboarding` command.

The Connect return URL is not proof that the account is ready. Only a verified
Stripe account webhook can update capabilities.

### 4. Record Stripe connection status

The webhook ingress verifies the signature over the raw body, includes the Stripe
event ID, resolves `event.account` through the route registry, and sends:

```text
RecordStripeAccountStatus
  -> StripeAccountStatusChanged
  -> stripe-connection projector
  -> dashboard snapshot
```

When charges become available, the event can route an internal command effect:

```text
StripeAccountStatusChanged
  -> RequestStripeCatalogSync effect with effect type COMMAND
  -> StripeCatalogSyncRequested
  -> follow-up alarm
```

The effect executor invokes the local catalog command processor directly. It must
not make an HTTP request back into the same Organisation DO.

Deauthorization emits `StripeConnectionDeauthorized`. Offer configuration remains
auditable, but `ActivateOffer` and `RequestHaggleSession` reject while the connected
account is not chargeable. Existing sessions remain readable and enter owner
attention before any new Checkout is prepared.

### 5. Synchronize the Stripe catalog

```mermaid
sequenceDiagram
    actor O as Owner or verified webhook
    participant Org as Organisation DO
    participant Q as Commerce queue
    participant WF as Workflows Worker
    participant ST as Connected Stripe account

    O->>Org: RequestStripeCatalogSync
    Org->>Org: StripeCatalogSyncRequested
    Org->>Q: SynchronizeStripeCatalog effect
    Q->>WF: CatalogSyncJob
    WF->>ST: List bounded active Products and Prices
    WF->>Org: RecordStripeCatalogSyncCompleted
    Org->>Org: StripeCatalogSynchronized
    Org-->>O: Projected catalog snapshot
```

The completion command contains a bounded, normalized snapshot, not arbitrary
Stripe JSON. A terminal integration response produces
`RecordStripeCatalogSyncAttention`; a transient response retries the queue message.
The consumer never sends another queue message itself.

Product and Price webhooks send `MarkStripeCatalogDirty`. The resulting
`StripeCatalogMarkedDirty` event schedules the same synchronization effect. Offer
and live-session snapshots are never silently rewritten by a catalog refresh.

## Offer actions

### 6. Create an offer

The processor mints the complete self-routing public ID before building the domain
command:

```text
ofr_live.<base64url(clerk_organization_id)>.<base64url(random_128_bits)>
```

```text
CreateOffer ApiCommand
  -> processor validates exact owner and mints offer_id
  -> OfferCommand::CreateOffer { offer_aggregate_id, offer_id, ... }
  -> OfferCreated
  -> offer-list, offer-detail, and public-offer projectors
  -> owner realtime snapshots
```

`OfferCreated` is a draft and has no effects. Creating commands carry the UUIDv5
aggregate ID, as required by the copied `Option<Aggregate>` model.

### 7. Edit offer configuration

Use one complete replacement command for the editable configuration:

```text
UpdateOfferConfiguration
  -> OfferConfigurationUpdated { config_version + 1, complete_config }
  -> offer projectors
  -> exact owner query snapshots plus public-offer stale or snapshot message
```

The configuration contains selected catalog snapshots, baseline basket,
negotiation policy, allowed origins, terms version, theme, response expectation,
currency, and billing cadence. Integer minor units are the only stored monetary
representation.

A complete replacement avoids partially saved product, price, and origin changes.
The domain validates required items, dependencies, price bounds, currency,
cadence, checked totals, origin syntax, and configured limits before emitting an
event. No external effect is required.

### 8. Activate, resume, pause, or retire an offer

```text
ActivateOffer
  -> processor loads Organisation, StripeConnection, StripeCatalog, and Offer
  -> pure Offer command receives a resolved ActivationContext
  -> OfferActivated
  -> offer projectors and realtime snapshots
```

Activation requires creator access, at least one exact HTTPS origin, a chargeable
connected account in the same mode, a compatible catalog snapshot, a valid
baseline, and complete customer-visible terms. The application layer resolves the
other local aggregate states; the Offer domain owns the activation decision.

```text
PauseOffer  -> OfferPaused  -> projectors -> no effect
RetireOffer -> OfferRetired -> projectors -> no effect
```

Pause and retirement block new SessionRequest creation immediately because that
processor loads the Offer aggregate. They do not rewrite or silently close an
existing Session DO.

## Public embed and session creation

### 9. Read public config and issue a bootstrap grant

This is intentionally not a domain command:

```text
GET public Offer query
  -> Organisation DO projected public-offer model
  -> Organisation query handler exact-matches the supplied Origin against private state
  -> sanitized public configuration plus config version and allow decision
  -> signed, short-lived, single-use bootstrap grant
```

The browser receives only public content and the grant. The origin allowlist,
hidden price limits, Stripe account ID, and creator ID stay server-side. Grant
issuance is not a durable business fact. The gateway places a cryptographically
random nonce in the signed grant. Its deterministic `session_id` makes consumption
durable as part of the corresponding SessionRequest stream.

### 10. Request a haggle session

The widget gateway performs Siteverify before it sends any command. The control
plane trusts only the internal gateway call, not a browser-supplied
`turnstile_valid` boolean.

```mermaid
sequenceDiagram
    actor C as Customer
    participant G as Widget gateway
    participant T as Turnstile Siteverify
    participant Org as Organisation DO
    participant S as Session DO

    C->>G: Email, bootstrap grant, Turnstile token, request_id
    G->>T: Verify token, action, hostname, and freshness
    T-->>G: Resolved success
    G->>Org: RequestHaggleSession ApiCommand over trusted binding
    Org->>Org: Load Organisation, Offer, StripeConnection, and StripeCatalog aggregates
    Org->>Org: HaggleSessionRequested on SessionRequest aggregate
    Org-->>G: session_id
    G-->>C: session_id and scoped customer token
    Org->>S: InitializeHaggleSession effect during alarm
    S->>S: HaggleSessionInitialized
```

The command processor:

1. verifies the signed bootstrap grant and its nonce
2. parses the organization route from `offer_id`
3. derives the Offer aggregate ID and loads it from the event stream
4. loads the creator-access, Stripe-connection, and catalog aggregates in the same
   Organisation DO
5. checks active state, exact origin, config version, payment readiness, catalog
   compatibility, rate-limit decision, and request idempotency
6. derives `session_id` deterministically from the authenticated random grant nonce,
   offer, and environment, then derives the customer participant ID and mints the
   token version, resume-link deadline, and SessionRequest aggregate ID before
   building the domain command
7. encrypts the customer-supplied contact address and one-time resume secret, and
   computes separate keyed HMACs for abuse controls and later token comparison

`HaggleSessionRequested` contains everything the initialization effect needs:

- session and request IDs
- authenticated bootstrap nonce and config version
- organization, offer, creator, and environment IDs
- exact Offer configuration and catalog snapshot
- connected Stripe account reference
- customer contact-email ciphertext, safe masked display, and email HMAC
- resume-secret ciphertext and hash
- encrypted owner notification destination
- request, resume-link, quote, and session deadlines
- public initial proposal and server-only negotiation policy

No plaintext email, token, or hidden rule is logged. The owner-inbox projector may
show an `initializing` row immediately with only the safe masked contact display
and an `unverified` label. Replaying a grant reaches the same SessionRequest
aggregate. It is an idempotent success only when all immutable input matches, and
otherwise is a conflict, so a one-time nonce cannot create a second Session DO.

The customer is authorized by the scoped participant token, not by the email
address. Negotiation becomes available as soon as the Session DO initializes. The
initial email is a convenience for returning to the session, equivalent to a
contact form acknowledgement, and is not an identity gate.

The customer participant ID is UUIDv5-derived from `session_id` and the customer
role, and every new session starts at token version 1. After the Organisation
command returns `session_id`, the trusted gateway can sign the initial scoped token
without returning extra domain state from the command. The token becomes usable
only after the Session DO has committed the matching initialization snapshot.

### 11. Initialize the Session DO and notify both parties

The Organisation process manager maps `HaggleSessionRequested` to one
`InitializeHaggleSession` effect. Its executor invokes the target Session DO's
internal domain endpoint. A repeated identical initialization is a successful
no-op; conflicting immutable input is rejected.

```mermaid
sequenceDiagram
    participant Org as Organisation DO
    participant S as Session DO
    participant NQ as Notification queue
    participant WF as Workflows Worker
    participant M as Email provider

    Org->>S: InitializeHaggleSession effect
    S->>S: HaggleSessionInitialized
    S->>NQ: SendCustomerSessionResume effect
    S->>NQ: SendOwnerSessionNotification effect
    S->>Org: ConfirmHaggleSessionInitialized effect
    NQ->>WF: Idempotent notification jobs
    WF->>M: Customer session resume link
    WF->>M: Owner notification with Clerk-protected route
    WF->>S: RecordNotificationDeliveryAccepted or Failed
    Org->>Org: HaggleSessionInitializationConfirmed
```

`HaggleSessionInitialized` creates an active session whose initial baseline is the
owner proposal and whose first turn belongs to the customer. The Session alarm
projects that state before dispatching the three effects. The owner notification
is therefore sent as soon as a real Session DO exists. Its route is not a bearer
credential. The owner sees the masked customer-supplied address labelled as
unverified.

`ConfirmHaggleSessionInitialized` updates the SessionRequest aggregate and owner
inbox. It mirrors initialization but does not authorize negotiation. If the
cross-DO confirmation is retried, the same session and initialization version make
it idempotent.

Email jobs carry a stable message ID and encrypted destination. After provider
acceptance, the Workflows Worker reports `RecordNotificationDeliveryAccepted`. A
terminal provider rejection reports `RecordNotificationDeliveryFailed`. If the DO
callback fails, the entire job retries with the same provider idempotency key so it
does not intentionally send a second message.

### 12. Send or consume a customer resume link

Send another link from an already authorized customer session:

```text
RequestCustomerResumeLink
  -> domain checks customer token, active status, cooldown, count, and deadline
  -> CustomerResumeLinkRequested with new encrypted secret and hash
  -> SendCustomerSessionResume effect
  -> RecordNotificationDeliveryAccepted or Failed result command
```

The ingress processor creates the new secret and passes ciphertext plus hash into
the pure command. The address remains unverified and the owner is not notified
again.

Resume:

```text
first-party resume confirmation POST
  -> ingress hashes the presented secret
  -> ResumeCustomerSession
  -> CustomerSessionResumed
  -> session projector and realtime snapshot
  -> participant token version rotated and a new scoped customer token issued
```

The domain checks hash equality, unused status, expiry, and session identity. This
does not activate the session or verify the address. It only exchanges possession
of the emailed bearer secret for a fresh session-scoped participant token. A bare
GET renders confirmation so link scanners cannot consume the secret. The result
route removes the token from the URL before analytics or external resources load.

Each resume record includes a stable resume ID and the exact next participant
token version. `CustomerSessionResumed` commits that version and marks the secret
consumed. Only after command success does the gateway sign the replacement token.
A retry with the same command ID and secret returns the same logical result, while
reuse under different input is rejected.

### 13. Join and reconnect

Joining is an authenticated read, not a business state change:

- the owner WebSocket upgrade verifies Clerk at ingress and the Session DO checks
  exact `organization_id` plus `owner_user_id`
- the customer presents a signed token scoped to the one `session_id`, participant
  ID, role, and token version
- the Session DO attachment stores only sanitized identity and subscription state
- reconnect sends the current query snapshot, never domain events

Presence, reconnect, typing, and read hints do not emit domain events. If the
product later needs a legal acknowledgement, that should be an explicit command
with its own event rather than inferring it from presence.

## Negotiation actions

### 14. Make a counterproposal

```text
MakeCounterProposal ApiCommand
  -> HaggleSession command processor authenticates actor
  -> HaggleSessionCommand::MakeCounterProposal
  -> CounterProposalMade
  -> session and proposal-history projectors
  -> realtime snapshots to both roles
  -> QueueTurnNotification effect
  -> SyncOwnerInboxSummary effect
```

The command carries `command_id`, `expected_session_version`, and
`based_on_proposal_version`. The domain checks active state, exact turn, actor role,
item permissions, dependencies, quantities, unit-amount bounds, cadence, currency,
note length, and checked arithmetic. It computes the complete proposal snapshot and
totals server-side.

`CounterProposalMade` contains the full replacement proposal, not a patch. It also
contains the encrypted destination and safe template fields needed by the
notification effect. The effect never reads the just-updated session projection.

The Organisation summary command carries only session version, status, turn,
public total, last activity, and route. `SessionRequest` accepts it only when its
session version is newer, then emits `HaggleSessionSummaryRecorded`. This mirror is
safe to retry and cannot change negotiation state.

### 15. Accept the current proposal

Sending a proposal means its sender already accepts it. Only the recipient can run:

```text
AcceptProposal
  -> ProposalAccepted
  -> AgreementReached
  -> CheckoutRequested
```

The command names the exact proposal version, terms hash, and expected session
version. The Session DO serializes an acceptance racing with a counter, close, or
expiry. Exactly one valid command wins.

`AgreementReached` freezes:

- complete products, quantities, and negotiated amounts
- one-time and recurring totals in integer minor units
- currency, cadence, tax treatment, terms version, and expiry
- both participant IDs and acceptance timestamps
- offer config version and catalog snapshot references
- canonical manifest plus `terms_hash`

`CheckoutRequested` carries a self-sufficient payment snapshot: connected account,
Stripe Product references, inline `price_data` inputs, agreement version, expected
totals, merchant-configured success and cancel routes, and quote deadline.
It produces `PrepareStripeCheckout`. `AgreementReached` separately produces the
recipient notification and owner-inbox summary.

### 16. Decline, close, or expire

```text
DeclineHaggleSession -> HaggleSessionDeclined
CloseHaggleSession   -> HaggleSessionClosed
ExpireHaggleSession  -> HaggleSessionExpired
```

Each event projects the terminal state, publishes realtime snapshots, queues at
most one appropriate recipient notification, and synchronizes the owner inbox. If
a Checkout Session exists, the event also produces `ExpireStripeCheckout`; its
workflow reports the resolved result with a command.

`ExpireHaggleSession` is issued by the Session DO's scheduler at the start of its
alarm, following the copied reaper pattern. Stored absolute deadlines are the
source of truth. Every participant command checks them even if an alarm wakes late.

Pausing the base Offer does not emit any of these session events. A live agreement
must not change because its template changed.

## Checkout and agreement handoff actions

### 17. Prepare Checkout

```mermaid
sequenceDiagram
    participant S as Session DO
    participant Q as Commerce queue
    participant WF as Workflows Worker
    participant ST as Connected Stripe account

    S->>Q: PrepareStripeCheckout effect
    Q->>WF: CheckoutJob with frozen agreement
    WF->>ST: Create Checkout Session using Stripe-Account and idempotency key
    WF->>S: RecordCheckoutPrepared
    S->>S: CheckoutPrepared
    S-->>S: Project and publish checkout-ready snapshot
```

The Stripe idempotency key is derived from environment, connected account,
`session_id`, agreement version, and checkout attempt. The Workflows Worker builds
Stripe form fields only from the effect payload. It never accepts browser amounts
or rereads a mutable Offer.

Before creation it checks that the account, currency, billing cadence, Product
references, and quote deadline still permit Checkout. It does not renegotiate or
silently change an agreement. A terminal integration problem sends
`RecordCheckoutAttention`; a transient failure retries the queue message.

```text
RecordCheckoutPrepared
  -> domain verifies agreement, attempt, account, amount, and currency
  -> CheckoutPrepared
  -> checkout projection and realtime snapshot
  -> QueueCheckoutReadyNotification
  -> SyncOwnerInboxSummary
```

The browser deliberately opens the stored Stripe-hosted URL. Merely opening or
returning from Stripe is not a payment event.

### 18. Regenerate an expired Checkout Session

```text
RequestCheckoutRegeneration
  -> domain proves agreement and quote are still valid
  -> CheckoutRegenerationRequested
  -> CheckoutRequested with attempt + 1
  -> PrepareStripeCheckout effect with a new Stripe idempotency key
```

The agreement version and terms hash do not change. If the quote has expired, the
command rejects and both parties must negotiate or accept again.

### 19. Retrieve the agreed manifest

```text
Merchant integration request
  -> authenticate organisation-scoped integration key
  -> resolve opaque agreement ID to Session DO
  -> prove Session organisation ownership and AgreementReached state
  -> return immutable merchant-safe manifest
```

The read is side-effect free and never rereads the mutable Offer. The response
contains the agreement identity, version, accepted line items, integer minor
amounts, totals, currency, cadence, terms version, terms hash, and expiry. It
excludes hidden negotiation policy, participant credentials, decrypted contact
data, and notification state.

Lets Haggle does not process payment, refund, dispute, invoice, or subscription
webhooks. The merchant owns those events and uses the agreement identity stored in
Checkout metadata to correlate its payment or order. A Stripe redirect or merchant
callback never changes Session state to paid.

## Process-manager routing tables

### Organisation DO events

| Event                                              | Effect                       | Effect destination                    |
| -------------------------------------------------- | ---------------------------- | ------------------------------------- |
| `StripeOnboardingRequested`                        | `PrepareStripeOnboarding`    | Commerce queue                        |
| `StripeOnboardingPrepared`                         | `RegisterStripeAccountRoute` | Stripe route registry DO              |
| `StripeAccountStatusChanged` when first chargeable | `RequestStripeCatalogSync`   | Local StripeCatalog command processor |
| `StripeCatalogSyncRequested`                       | `SynchronizeStripeCatalog`   | Commerce queue                        |
| `StripeCatalogMarkedDirty`                         | `SynchronizeStripeCatalog`   | Commerce queue                        |
| `HaggleSessionRequested`                           | `InitializeHaggleSession`    | Session DO internal command           |

Offer lifecycle events deliberately have no effects. They project state and alter
the result of later strong decisions.

### Session DO events

| Event                         | Effects                                                                                     |
| ----------------------------- | ------------------------------------------------------------------------------------------- |
| `HaggleSessionInitialized`    | Customer resume email, initial owner notification, Organisation initialization confirmation |
| `CustomerResumeLinkRequested` | Customer resume email                                                                       |
| `CounterProposalMade`         | Turn-recipient notification, owner-inbox summary                                            |
| `AgreementReached`            | Agreement notification, owner-inbox summary                                                 |
| `CheckoutRequested`           | Stripe Checkout preparation                                                                 |
| `CheckoutPrepared`            | Customer Checkout-ready notification, owner-inbox summary                                   |
| `CheckoutAttentionRequired`   | Owner attention notification, owner-inbox summary                                           |
| `HaggleSessionDeclined`       | Recipient notification, owner-inbox summary                                                 |
| `HaggleSessionClosed`         | Recipient notification, owner-inbox summary, optional Stripe Checkout expiry                |
| `HaggleSessionExpired`        | Optional recipient notification, owner-inbox summary, optional Stripe Checkout expiry       |

Every notification effect includes its own encrypted destination, template ID,
safe template fields, channel, and stable message ID. Every Checkout effect includes
the frozen agreement. Every owner-inbox effect includes a complete sanitized
summary. None depends on a read model that the same alarm just changed.

## Workflow outcomes

| Job               | Retryable outcome                            | Terminal outcome command           | Success command                      |
| ----------------- | -------------------------------------------- | ---------------------------------- | ------------------------------------ |
| Stripe onboarding | Queue retry with same Stripe idempotency key | `RecordStripeOnboardingAttention`  | `RecordStripeOnboardingPrepared`     |
| Catalog sync      | Queue retry                                  | `RecordStripeCatalogSyncAttention` | `RecordStripeCatalogSyncCompleted`   |
| Notification send | Queue retry with same message ID             | `RecordNotificationDeliveryFailed` | `RecordNotificationDeliveryAccepted` |
| Checkout creation | Queue retry with same Stripe idempotency key | `RecordCheckoutAttention`          | `RecordCheckoutPrepared`             |
| Checkout expiry   | Queue retry                                  | `RecordCheckoutExpiryAttention`    | `RecordCheckoutExpired`              |

A `5xx`, timeout, connection problem, or provider rate limit is retryable. A
validated permanent configuration or contract problem is terminal and must become
visible state through a result command before the message is acknowledged. Unknown
or malformed queue messages are poison-safe terminal failures.

## Idempotency and concurrency contract

1. Every mutating wire command carries `command_id`. Session creation also carries
   a stable client-generated `request_id`. Its `session_id` is deterministic for
   the signed grant nonce, offer, and environment.
2. The SessionRequest stream is the durable consumption record for that grant.
   SessionRequest and HaggleSession aggregates remember the command IDs needed for
   bounded replay safety. Creating commands are idempotent only when immutable
   input matches.
3. Participant commands carry `expected_session_version`. Proposal actions also
   carry the exact proposal version and terms hash they address.
4. The wasm event store has no expected-version append because a DO serializes
   writes. Domain versions still reject stale user intent.
5. Each process-manager effect key is derived from aggregate ID, global event
   sequence, and effect discriminator. The copied effect ledger persists it before
   dispatch and retries `PENDING` or `DISPATCHED` rows.
6. Queue jobs copy that effect key. Provider requests derive their own stable
   idempotency key from it.
7. Integration result commands include provider event or operation IDs. Aggregates
   deduplicate them before emitting another event.
8. If a provider call succeeds and the DO callback fails, the queue message retries
   the same provider operation and callback.
9. The owner inbox accepts only a newer `session_version`, so cross-DO delivery can
   be duplicated or reordered without regressing the summary.

## Projection and realtime map

### Organisation DO read models

- `NotificationSettingsView`
- `StripeSetupView`
- `StripeCatalogView`
- `OfferLibraryView`
- composite `OfferWorkbenchView` from Offer, StripeConnection, and StripeCatalog
  events
- authenticated `OfferInstallView`
- `PublicOfferView` without hidden limits or origins
- `OwnerInboxView` from SessionRequest events and summary callbacks

### Session DO read models

- role-sanitized `OwnerHaggleView`
- separately sanitized `CustomerHaggleView`
- privileged `SessionDiagnosticsView`

Each view is purpose-built for one island and may contain current proposal,
immutable ledger, agreement, Checkout, and notification fields appropriate to its
role. The field contracts, routes, and realtime scopes
are defined in [UI_SCREEN_PLAN.md](UI_SCREEN_PLAN.md).

The alarm always:

1. runs scheduler and expiry commands
2. projects new events
3. publishes exact query snapshots or stale markers
4. persists and dispatches process-manager effects
5. schedules a follow-up alarm when a local command effect created more events

The browser therefore sees committed state before an email or Stripe job is
attempted. A failed effect cannot erase the domain fact that requested it.

## Tests required for the flow

### Pure aggregate tests

- every creating command rejects `Some(state)` and every non-creating command
  rejects `None`
- offer activation matrix across owner access, origins, Stripe mode and status,
  catalog compatibility, baseline validity, and terms
- session request against active, paused, updated, and retired Offer versions
- resume-link expiry, reuse, send cooldown, and participant token-version rotation
- proposal policy, checked totals, turn ownership, stale versions, and command
  replay
- accept racing counter, close, and expiry under both serialized orders
- Checkout callbacks with wrong agreement, account, amount, currency, attempt, or
  provider operation ID
- replay of every event stream reconstructs the same aggregate state

### Projector tests

- each event maps to the intended row without side effects
- public Offer query response never contains hidden floors, creator IDs, connected
  account IDs, origin lists, or encrypted fields
- role-specific Session queries cannot expose the other role's private fields
- owner inbox ignores duplicate and older summary versions
- SQLite booleans use `TEXT` values and schema changes bump `SCHEMA_VERSION`

### Process-manager tests

- each event in the routing tables produces exactly the listed effects
- unrelated events produce none
- effect keys are stable and unique per event and discriminator
- effect payloads are self-sufficient and contain no plaintext email or token
- projectors complete before effects are dispatched
- a local command effect causes a follow-up alarm

### Workflow tests

- retryable and terminal provider responses are classified correctly
- a successful external call followed by a failed DO callback is safe to retry
- Stripe requests reuse the same idempotency key and connected account header
- Connect lifecycle webhook signature, account route, and event deduplication all
  fail closed
- merchant agreement reads reject missing, wrong, and cross-organisation credentials
- notification jobs reuse stable message IDs

### End-to-end tests

- an Offer pause committed before session authorization prevents Session DO
  initialization
- an Offer update after authorization does not change the Session snapshot
- one email submission produces one Session DO and one owner notification under
  retries
- delayed or terminal customer-email delivery does not block the first proposal
- a consumed resume link rotates access once without creating or activating a
  session
- two browsers counter and accept with disconnects and reconnects
- one agreement produces one logical Checkout under repeated jobs and callbacks
- both Checkout metadata and the authenticated merchant endpoint identify the same
  immutable agreement
- no redirect or browser callback can create a paid state
- owner inbox lag never changes the authoritative Session outcome

## Implementation order

1. Add the new wire commands, queries, job DTOs, routing helpers, and UUIDv5 ID
   helpers to the copied `cloud-core`.
2. Add Organisation-side `StripeConnection`, `StripeCatalog`, `Offer`, and
   `SessionRequest` aggregate slices.
3. Add their projectors, query handlers, schema calls, schema-version bump,
   realtime dependencies, and process-manager routes.
4. Copy the Workspace DO into the narrow `HaggleSession` slice and delete unrelated
   aggregates only after initialization, projection, alarm, WebSocket, and effect
   tests pass.
5. Add a narrow Stripe route registry only when Connect lifecycle webhooks are
   implemented.
6. Reduce the Workflows Worker to the jobs and result commands listed above.
7. Connect the widget gateway only after direct command and process-manager tests
   prove the complete session-creation chain.

This order makes one event-driven vertical slice work before UI breadth or
repository-wide renaming.
