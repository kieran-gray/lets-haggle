# Event-sourcing flows

## Purpose and status

This document describes the implemented hackathon MVP. It is an operational map
of the commands, aggregates, stored events, projections, effects, and workflow
callbacks that exist in the repository.

The following previously planned capabilities are deliberately outside the MVP:

- a separate Organisation account aggregate
- owner-driven session close
- requesting an additional resume email from an active session
- Checkout regeneration
- agreement or Checkout-ready notification emails
- separate `AgreementReached` and `CheckoutRequested` event rows

The current Haggle aggregate emits one state-carrying event per successful
transition. Each event has a past-tense kind and the complete resulting aggregate
snapshot. This makes replay deterministic and keeps process-manager effects
self-sufficient, while leaving delta events as a later evolution.

## Execution model

```mermaid
flowchart LR
    A[Actor or verified callback]
    I[Ingress Worker]
    W[cloud-core wire command]
    P[Command processor]
    D[Aggregate decision]
    E[(DO-local event stream)]
    R[(Read model or role-safe state view)]
    PM[(Persisted effect ledger)]
    X[Effect executor]
    Q{{Queue or target DO}}
    WF[Workflows Worker]
    EXT[Email, Nango, or Stripe]
    C[Result command]

    A --> I
    I --> W
    W --> P
    P --> D
    D --> E
    E --> R
    E --> PM
    PM --> X
    X --> Q
    Q --> WF
    WF --> EXT
    WF --> C
    C --> P
```

The boundaries are:

- `cloud-core` commands and queries are Serde wire contracts.
- Command processors authenticate, resolve time and local aggregate dependencies,
  and translate wire commands into pure domain commands.
- Aggregates decide and emit events without Cloudflare, storage, queue, or HTTP
  dependencies.
- The Organisation DO projects events into SQL read models.
- The Session DO maps role-safe views directly from its authoritative aggregate.
- Projectors never call external services.
- Process managers derive stable effects, persist them, then dispatch them from an
  alarm.
- Workflows perform external I/O and report the outcome with another command.

## Aggregate boundaries

### Organisation Durable Object

One Organisation DO contains four independent aggregate types:

| Aggregate | Responsibility |
| --- | --- |
| `Offer` | Versioned draft, active, or paused offer configuration and policy |
| `SessionRequest` | Durable session-creation consumption record and monotonic owner-inbox summary |
| `StripeConnection` | Nango authorization lifecycle and verified Stripe account binding |
| `StripeCatalog` | Bounded Product and Price snapshot plus synchronization lifecycle |

Co-location serializes Offer updates against new session authorization without
merging their streams. Clerk remains the identity authority; there is no
Organisation account aggregate in the MVP.

### HaggleSession Durable Object

Each Session DO contains one `HaggleSession` aggregate addressed by the public
`session_id`. It owns:

- the frozen authorized Offer configuration
- customer and owner participant identity
- current turn and session version
- the complete proposal ledger
- the frozen agreement
- Checkout preparation state
- notification outcomes
- resume-secret consumption and participant-token version
- expiry

The Organisation owner inbox is an eventually consistent mirror. It cannot
counter, accept, decline, resume, expire, or prepare Checkout.

## Implemented action registry

| Action | Deciding aggregate | Command | Stored event | External effect |
| --- | --- | --- | --- | --- |
| Begin Stripe authorization | `StripeConnection` | `InitiateStripeConnection` | `StripeConnectionInitiated` | Authenticated ingress creates the Nango session |
| Record Stripe authorization | `StripeConnection` | `ActivateStripeConnection` or `FailStripeConnection` | `StripeConnectionActivated` or `StripeConnectionAuthFailed` | Ingress separately requests initial catalog sync |
| Disconnect Stripe | `StripeConnection` | `DisconnectStripeConnection` | `StripeConnectionDisconnected` | None |
| Synchronize catalog | `StripeCatalog` | `RequestStripeCatalogSync` | `StripeCatalogSyncRequested` | Commerce queue |
| Record catalog result | `StripeCatalog` | `RecordStripeCatalogSyncSucceeded` or `RecordStripeCatalogSyncFailed` | Matching catalog result event | None |
| Create offer | `Offer` | `CreateOffer` | `OfferCreated` | None |
| Update offer | `Offer` | `UpdateOffer` | `OfferConfigurationUpdated` | None |
| Activate offer | `Offer` | `ActivateOffer` | `OfferActivated` | None |
| Pause offer | `Offer` | `PauseOffer` | `OfferPaused` | None |
| Request session | `SessionRequest` | `RequestHaggleSession` | `HaggleSessionRequested` | Initialize target Session DO |
| Confirm initialization | `SessionRequest` | `ConfirmHaggleSessionInitialized` | `HaggleSessionInitializationConfirmed` | None |
| Mirror session state | `SessionRequest` | `RecordHaggleSessionSummary` | `HaggleSessionSummaryRecorded` when newer | None |
| Initialize session | `HaggleSession` | internal initialization | `HaggleSessionInitialized` | Initial customer email, owner email, Organisation confirmation and summary |
| Resume customer | `HaggleSession` | `ResumeCustomerSession` | `HaggleCustomerResumed` | Owner-inbox summary |
| Counter | `HaggleSession` | `MakeCounterProposal` | `HaggleCounterProposed` | Owner email for a customer counter; owner-inbox summary |
| Accept | `HaggleSession` | `AcceptProposal` | `HaggleProposalAccepted` | Stripe Checkout job when configured; owner-inbox summary |
| Decline | `HaggleSession` | `DeclineHaggleSession` | `HaggleSessionDeclined` | Owner-inbox summary |
| Expire | `HaggleSession` | internal expiry command | `HaggleSessionExpired` | Owner-inbox summary |
| Record notification result | `HaggleSession` | `RecordNotificationDelivery` | `HaggleNotificationDeliveryRecorded` | Owner-inbox summary |
| Record Checkout success | `HaggleSession` | `RecordCheckoutPrepared` | `HaggleCheckoutPrepared` | Owner-inbox summary |
| Record Checkout problem | `HaggleSession` | `RecordCheckoutAttention` | `HaggleCheckoutAttentionRequired` | Owner-inbox summary |

Merchant-managed offers stop at the frozen agreement. Stripe-hosted offers attach
Checkout preparation state to that same agreement. No command or event represents
payment success.

## Strong session creation

Public Offer reads use the DO-local projection so they can briefly lag. That
projection is not an authorization boundary.

```mermaid
sequenceDiagram
    actor C as Customer
    participant G as Widget gateway
    participant T as Turnstile
    participant Org as Organisation DO
    participant S as Session DO

    C->>G: Contact, signed grant, Turnstile proof
    G->>T: Verify proof and hostname
    G->>Org: RequestHaggleSession over trusted binding
    Org->>Org: Reload authoritative Offer aggregate
    Org->>Org: Check active state, version and exact origin
    Org->>Org: Commit HaggleSessionRequested
    Org-->>G: Stable session and participant IDs
    G-->>C: Scoped participant token
    Org->>S: Persisted InitializeHaggleSession effect
    S->>S: Commit HaggleSessionInitialized
    S->>Org: Persisted confirmation and summary effects
```

`RequestHaggleSession` freezes the current public and private Offer configuration,
the owner ID, Stripe binding, masked contact display, encrypted contact and resume
secret, hashes, and absolute deadlines.

The signed grant determines the stable request and session IDs. Retrying the same
request loads the existing SessionRequest and passes a candidate built from its
frozen Offer snapshot and deadlines through the aggregate's immutable-input
comparison. Encryption nonce changes are ignored. Changed identity, contact HMAC,
resume hash, Offer identity, version, or participant identity are rejected.

## Negotiation and agreement

Every proposal is a complete replacement snapshot. Participant commands carry:

- a stable command ID
- expected session version
- the proposal version they address
- the terms hash for acceptance

The aggregate verifies lifecycle, deadline, actor, turn, item completeness,
quantity and amount limits, dependency rules, currency, billing cadence, note
length, and checked integer arithmetic.

Acceptance is one serialized transition:

```text
AcceptProposal
  -> verify recipient, session version, proposal version, and terms hash
  -> freeze Agreement in aggregate state
  -> set merchant-handoff or Stripe Checkout preparation state
  -> emit HaggleProposalAccepted with the complete resulting snapshot
```

For Stripe-hosted offers, the Session process manager builds the Checkout job only
from the frozen agreement and catalog references in that event. For
merchant-managed offers, the owning merchant retrieves the immutable agreement
through the organization-scoped agreement API.

## Resume semantics

The emailed URL contains a one-time bearer secret. A GET renders confirmation and
does not consume it. The confirmation POST hashes the secret and sends an internal
`ResumeCustomerSession` command.

The first successful command rotates the participant token version and clears the
resume hash. An exact retry with the same command ID is a successful no-op and
returns the current token version. Reuse with a different command ID remains
invalid.

The MVP sends the initial resume email only. Requesting another resume email from
an already authorized session is deferred.

## Projection and realtime behavior

The Organisation DO has separate SQL projections for Offers, owner Haggles,
Stripe connections, and Stripe catalogs. On a successful alarm pass it:

1. projects a bounded event batch;
2. publishes updated query snapshots to Organisation WebSockets;
3. persists and dispatches process-manager effects;
4. schedules another zero-delay alarm when work remains.

The Session DO has no separate projection tables. A successful command is applied
to the aggregate and role-safe snapshots are published immediately. Its alarm:

1. applies expiry when the stored deadline has passed;
2. derives and dispatches persisted effects;
3. schedules another immediate alarm while effects remain;
4. otherwise schedules the absolute session deadline.

Aggregate caches are stored in DO-local SQLite and are disposable. Event streams
remain authoritative across object eviction or restart.

## Process-manager routing

### Organisation events

| Event | Effect |
| --- | --- |
| `HaggleSessionRequested` | Internal initialization command to the target Session DO |
| `StripeCatalogSyncRequested` | Catalog synchronization job on the commerce queue |

Offer and Stripe lifecycle result events update projections but have no direct
external effect.

### Session events

Every Session event produces a monotonic `RecordHaggleSessionSummary` effect for
the Organisation DO. Additional effects are:

| Event | Additional effects |
| --- | --- |
| `HaggleSessionInitialized` | Customer resume email, owner notification, Organisation initialization confirmation |
| Customer `HaggleCounterProposed` | Owner notification |
| `HaggleProposalAccepted` with Stripe preparation | Stripe Checkout job |

All effect keys derive from session or aggregate identity, event sequence, and an
effect discriminator. Effect payloads are persisted before dispatch. Replaying
effect derivation is safe because the ledger enforces unique idempotency keys.

## Workflow outcomes

| Job | Retryable failure | Terminal result | Success result |
| --- | --- | --- | --- |
| Catalog sync | Queue retry | `RecordStripeCatalogSyncFailed` | `RecordStripeCatalogSyncSucceeded` |
| Notification | Queue retry with the same message ID | `RecordNotificationDelivery` with `accepted = false` | `RecordNotificationDelivery` with `accepted = true` |
| Checkout | Queue retry with the same Stripe idempotency key | `RecordCheckoutAttention` | `RecordCheckoutPrepared` |

Malformed queue messages are acknowledged and dropped as poison messages.
Validated terminal provider or configuration failures are recorded before the
message is acknowledged. A retryable error asks the queue to retry.

If an external call succeeds and the result command fails, the queue repeats the
same provider operation and callback. Stripe receives the same idempotency key.
Notification requests receive the same message ID and idempotency header.

## Idempotency and concurrency contract

1. Durable Objects are the single writers for their local event streams.
2. Load, aggregate decision, and save happen without awaiting external I/O.
3. Repositories append all events from one command through atomic
   `append_batch`.
4. The event store has no expected-version check because the DO serializes writes.
5. Offer configuration and participant session versions reject stale user intent.
6. SessionRequest uses a stable request ID and requires equivalent immutable
   input on retry.
7. HaggleSession remembers a bounded set of command IDs. Exact command retries
   return the current logical result without emitting another event.
8. Cross-DO owner-inbox summaries apply only when `session_version` is newer.
9. Process-manager, queue, Stripe, and callback operations reuse stable
   idempotency keys.

The event-sourcing kernel is not safe behind concurrent writers without adding an
expected stream version and a matching uniqueness constraint. That is not needed
for the current Durable Object deployment.

## Focused verification

The important tests for this model are:

- Offer validation, lifecycle, checked totals, and stale configuration versions
- SessionRequest exact retry and changed immutable input
- proposal policy, turn ownership, stale versions, deadline checks, and replay
- exact resume retry versus different-command secret reuse
- agreement freezing and Checkout callback identity
- owner-inbox monotonic summary updates
- atomic event-batch failure behavior
- workflow retryable versus terminal result handling
- merchant agreement authorization and field redaction

The deterministic demo exercises the actual local command, event, projection,
effect, queue, realtime, and Checkout paths while replacing external providers at
their boundaries.
