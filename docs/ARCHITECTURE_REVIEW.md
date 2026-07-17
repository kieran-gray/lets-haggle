# Rust Architecture Review

## Current architecture and dependency flow

The codebase implements two event-sourced Durable Object boundaries:

```text
Browser / Widget / Merchant API / Nango webhook
                    |
                    v
          Cloud Worker ingress
   Clerk / gateway-secret / API-key auth
                    |
          X-User-Info context
                    |
        +-----------+-----------+
        |                       |
        v                       v
 Organisation Durable Object   HaggleSession Durable Object
 - Offer aggregates            - one negotiation aggregate
 - SessionRequest aggregates   - role authorization
 - StripeConnection            - authoritative session views
 - StripeCatalog               - expiry alarm
 - SQL event store             - SQL event store
 - SQL projections             - persisted effect ledger
 - WebSocket subscriptions     - WebSocket clients
 - persisted effect ledger
        |                       |
        +----------+------------+
                   |
            Cloudflare Queues
                   |
                   v
            Workflows Worker
      Stripe/Nango/Email/Clerk calls
                   |
           idempotent result commands
                   |
              Durable Objects
```

The compile-time crate graph is approximately:

```text
cloud-core <--------- cloud-worker
     ^                    |
     |                    +------> event-sourcing-rs
     |                    |
     +----- workflows     +------> workers-shared ----> Cloudflare worker
                                      ^
                                      |
                                 auth-service
```

The apparent crate direction is reasonable, but `cloud-core` semantically combines domain value
objects, browser commands, query DTOs, realtime messages, and queue jobs. Consequently, domain
modules depend on a crate that is partly transport and messaging contract.

The main command path is:

```text
wire command
  -> transport authorization
  -> application command processor
  -> aggregate.handle_command()
  -> deterministic domain events
  -> SQL event store
  -> aggregate cache
  -> zero-delay alarm
  -> projections
  -> persisted/process effects
```

Both Durable Objects now derive persisted, independently retryable effects from committed events
before performing cross-object or queue I/O.

## Executive summary

This is a coherent MVP architecture with good aggregate boundaries, strong negotiation invariants,
frozen agreement data, checked money arithmetic, role-specific views, and an appropriate
one-session-per-Durable-Object model. The Organisation effect ledger is particularly sound as a
starting point.

The initial review found three urgent risks around session deadlines, coarse session-effect
checkpointing, and authorization-sensitive Stripe decisions based on eventual projections. Those
findings were remediated on 2026-07-17. Participant commands now enforce parsed absolute
deadlines, Session alarms apply local expiry before external work, Session effects use the same
persisted per-effect ledger pattern as Organisation effects, and integration resolution reads the
current StripeConnection aggregate.

The highest remaining risks are event-schema evolution and permanently stalled recovery paths.

No inherent nondeterministic replay was found in the current domain logic: time, identifiers, and
external results are supplied to commands before events are emitted. No important dependence on
ephemeral Durable Object memory was found either. State, checkpoints, session identity, and
WebSocket attachments are persisted appropriately for eviction and hibernation. Cloudflare
explicitly discards ordinary in-memory state on hibernation or eviction, so this is an important
positive property. See the
[Cloudflare lifecycle documentation](https://developers.cloudflare.com/durable-objects/concepts/durable-object-lifecycle/).

The recommended direction is incremental hardening, not a rewrite.

## Prioritized findings

### 1. Session deadlines can be bypassed

**Severity:** Critical  
**Type:** Correctness, commercial integrity
**Status:** Resolved on 2026-07-17

**Affected:** [`HaggleSession::ensure_open_at`](../apps/cloud/worker/src/haggle_session/write_side/domain/haggle_session/aggregate.rs),
[`Counter`](../apps/cloud/worker/src/haggle_session/write_side/domain/haggle_session/commands.rs),
[`Accept`](../apps/cloud/worker/src/haggle_session/write_side/domain/haggle_session/commands.rs),
[`Decline`](../apps/cloud/worker/src/haggle_session/write_side/domain/haggle_session/commands.rs),
[`HaggleSessionDurableObject::alarm`](../apps/cloud/worker/src/haggle_session/mod.rs)

**Original evidence:** `ensure_open()` checked only `lifecycle == Active`. `Counter`, `Accept`, and
`Decline` received a server-generated `occurred_at` but never compared it with
`initialization.expires_at`. The alarm called external effects before applying `Expire`.

**Why it matters:** A delayed or repeatedly failing effect can leave the aggregate active past its
deadline. A participant can then accept an expired proposal, producing a frozen agreement and
potentially a Checkout job. Cloudflare alarms are at-least-once but have only six automatic
retries, so the alarm cannot be treated as the source of time truth. See
[Cloudflare alarm semantics](https://developers.cloudflare.com/durable-objects/api/alarms/).

**Implemented:** `ensure_open_at` parses RFC 3339 timestamps and guards Counter, Accept, and
Decline at the aggregate boundary. Expiry and resume deadlines use the same comparison instead of
string ordering. A due participant command first persists the `Expired` transition and then
returns a closed response; the alarm also applies local expiry before invoking the process manager.
A regression test covers all three participant commands at the exact deadline using an equivalent
non-UTC offset.

### 2. Stored events have no usable evolution strategy

**Severity:** High  
**Type:** Correctness, architecture, security/privacy

**Affected:** [`Event::event_version`](../packages/event-sourcing-rs/src/write_side/event.rs),
[`aggregate_repository::fold`](../packages/event-sourcing-rs/src/write_side/aggregate_repository.rs),
[`DomainEvent::envelope_from_row`](../apps/cloud/worker/src/organisation/domain_event.rs),
[`HaggleSessionEvent`](../apps/cloud/worker/src/haggle_session/write_side/domain/haggle_session/events.rs)

**Evidence:**

- Every event defaults to version 1.
- Replay deserializes `event_data` directly into the current Rust enum, ignoring `event_type` and
  `event_version`.
- Organisation projection decoding similarly selects only on `aggregate_type`.
- Every session event embeds a complete `HaggleSessionSnapshot`; replay replaces the entire
  aggregate with that snapshot.

**Why it matters:** Adding or changing a required field can make all historical streams and
projections undecodable. Session events repeatedly copy the complete proposal ledger,
initialization, encrypted contact data, and resume data. With unlimited proposals, storage growth
is approximately quadratic in session length and encrypted PII is duplicated throughout an
immutable stream.

Snapshot replacement makes replay deterministic today, but it converts every internal state field
into a permanent event schema.

**Recommendation:**

1. Introduce a decoder keyed by `(aggregate_type, event_type, event_version)`.
2. Add explicit upcasters and committed V1 replay fixtures before changing schemas.
3. Keep a V1 snapshot decoder, but emit minimal fact-oriented V2 session events for new writes.
4. Store optimization snapshots separately with their own version.
5. Enforce a domain-level maximum proposal count.

### 3. Session side effects do not have an outbox-level unit of recovery

**Severity:** High  
**Type:** Correctness, resilience
**Status:** Resolved on 2026-07-17

**Affected:** [`Session ProcessManager`](../apps/cloud/worker/src/haggle_session/write_side/process_manager/manager.rs),
[`EffectLedger`](../apps/cloud/worker/src/haggle_session/write_side/process_manager/ledger.rs),
[`SessionEffectExecutor`](../apps/cloud/worker/src/haggle_session/write_side/process_manager/executor.rs),
[`send_email`](../apps/cloud/workflows/src/workflows/haggle_notification.rs)

**Original evidence:** For one event, the dispatcher could call Organisation twice, enqueue multiple
notifications, enqueue Checkout, and only then save one sequence checkpoint. If a later operation
failed, every earlier operation was repeated.

The generated message and Stripe keys are stable, which is good. Organisation commands are largely
idempotent and Stripe receives an idempotency key. Email delivery, however, has no local delivery
ledger. The code supplies an `Idempotency-Key` header, but no documented idempotency guarantee for
that header was found in the current
[Cloudflare Email Sending API](https://developers.cloudflare.com/api/resources/email_sending/methods/send/).

**Why it matters:** Partial failure can produce duplicate email, repeated queue traffic,
head-of-line blocking for later events, and the expiry defect described above.

**Implemented:** The Session DO now mirrors the Organisation process-manager structure. It derives
one persisted row for each Organisation command, notification message, and commerce message, with
stable idempotency keys and independent attempt, error, and completion state. Event scanning and
effect dispatch are separate phases, completed effects are not repeated when another destination
fails, and alarms reschedule while unprocessed event batches remain. Failed dispatches retain
retryable ledger rows for the Durable Object alarm retry.

The separate recommendation to establish a provider-supported email delivery idempotency contract
remains open.

### 4. Projection, effect, and queue recovery can terminate permanently

**Severity:** High  
**Type:** Operational correctness, resilience

**Affected:** [`SyncProjectionProcessor`](../packages/event-sourcing-rs/src/read_side/projection_driver.rs),
[`ProcessManager::dispatch_pending_effects`](../apps/cloud/worker/src/organisation/write_side/process_manager/manager.rs),
[`EffectLedger`](../apps/cloud/worker/src/organisation/write_side/process_manager/ledger.rs),
[`wrangler.jsonc`](../apps/cloud/workflows/wrangler.jsonc),
[`workflows::consume_commerce`](../apps/cloud/workflows/src/lib.rs)

**Evidence:**

- A projector is skipped permanently after five errors.
- Event decoding occurs before per-projector error accounting, so an undecodable event can
  repeatedly fail without faulting or quarantining any projector.
- Organisation effects become `FAILED` after six attempts and are no longer selected.
- No operator-facing reset/replay path was found.
- Both queues have `max_retries: 3` but no dead-letter queue.
- Invalid payloads are acknowledged and dropped.

Without a DLQ, Cloudflare permanently deletes messages after the retry limit. See the
[Cloudflare DLQ documentation](https://developers.cloudflare.com/queues/configuration/dead-letter-queues/).

**Why it matters:** A transient outage or poison event can leave an initializing session,
Checkout, catalog, or read model permanently stuck while the system continues serving stale data.

**Recommendation:** Add DLQs and consumers first. Then add:

- projector health and lag reporting;
- poison-event quarantine with sequence and decode error;
- authenticated reset/rebuild commands;
- effect replay from `FAILED`;
- durable rearming beyond the platform's bounded alarm retries;
- alerts for projection lag, failed effects, and DLQ depth.

The projection SQL is generally idempotent through upserts, `INSERT OR IGNORE`, and monotonic
version conditions. Preserve and formalize that with replay tests.

### 5. Stripe authorization-sensitive reads use eventual projections

**Severity:** High  
**Type:** Correctness, security boundary
**Status:** Resolved on 2026-07-17

**Affected:** [`ResolveStripeConnectionForIntegration`](../apps/cloud/worker/src/organisation/read_side/query_handler.rs),
[`resolve_stripe_binding`](../apps/cloud/workflows/src/workflows/haggle_checkout.rs),
[`resolve_connection`](../apps/cloud/worker/src/ingress/api/routes/stripe_nango.rs)

**Original evidence:** The internal integration query read `stripe_connection_repository`, a
projected read model. Checkout then uses that response to decide whether a connection is active and
still bound to the accepted account.

**Why it matters:** A disconnect event may already be committed while the projection still says
`Active`. Checkout can therefore proceed using a revoked or stale integration. The provider may
later reject the request, but the application invariant is supposed to be enforced before the
external call.

**Implemented:** `ResolveStripeConnectionForIntegration` now loads the `StripeConnection`
aggregate through the Organisation DO's aggregate repository and maps that authoritative state to
the internal integration response. Checkout and Nango callback validation already use this query.
Owner dashboards and lists remain projection-backed.

### 6. Idempotency and optimistic concurrency guarantees are inconsistent

**Severity:** Medium  
**Type:** Correctness, architecture

**Affected:** [`CreateOffer`](../apps/cloud/worker/src/organisation/write_side/application/command_processors/offer.rs),
[`SessionRequestCommandProcessor`](../apps/cloud/worker/src/organisation/write_side/application/command_processors/session_request.rs),
[`processed_command_ids`](../apps/cloud/worker/src/haggle_session/write_side/domain/haggle_session/aggregate.rs),
[`EventStoreTrait`](../packages/event-sourcing-rs/src/write_side/event_store.rs),
[`CachedAggregateRepository::save`](../packages/event-sourcing-rs/src/write_side/aggregate_repository.rs)

**Evidence:**

- `CreateOffer` mints a new random ID and has no command ID, so an ambiguous client retry can
  create a second offer.
- The SessionRequest processor returns early after comparing only request and session IDs,
  bypassing the aggregate's stronger immutable-input comparison.
- Session deduplication retains only the most recent 256 command IDs and does not retain the
  original result or input hash.
- The event-store port supports only one-event append and has no expected stream version.
- The generic repository loops over multiple appends; its test accepts partial append failure and
  checks only cache invalidation.

Current risk is reduced because the Durable Object critical command path performs synchronous
storage work without an intervening external `await`, and Cloudflare coalesces such writes into an
implicit atomic transaction. See
[Cloudflare SQLite transaction semantics](https://developers.cloudflare.com/durable-objects/api/sqlite-storage-api/).
Client-supplied session/config versions also reject stale intent.

**Recommendation:** Introduce a shared command envelope containing `command_id` and an immutable
input hash. Persist the outcome/revision for the command's lifetime. Replace `append` with
`append_batch(events, expected_stream_version)` and enforce a unique
`(aggregate_id, stream_version)` constraint. Have SessionRequest idempotency reach the aggregate
rather than short-circuiting it.

### 7. Layering is structurally named but not semantically enforced

**Severity:** Medium  
**Type:** Architecture, maintainability

**Status:** Partially resolved on 2026-07-17

**Affected:** [`cloud-core::lib`](../packages/cloud-core/src/lib.rs),
[`haggle_session::domain`](../apps/cloud/worker/src/haggle_session/write_side/domain/haggle_session/mod.rs),
[`AuthError -> worker::Response`](../services/auth-service/src/domain/exceptions.rs), Stripe catalog
domain commands/events

**Evidence:**

- `cloud-core` exports API commands, queries, queue jobs, realtime messages, domain values, and read
  models from one crate.
- `HaggleSession` originally constructed `CustomerHaggleView`, `OwnerHaggleView`, and
  `MerchantAgreementView` directly.
- StripeCatalog domain events contain `StripeCatalogSyncJob`, a queue contract with
  integration-routing details.
- The auth domain directly implements conversion to `worker::Response`.

**Why it matters:** Browser or queue schema changes can alter persisted event schemas and domain
compilation. Domain testing requires more shared-contract knowledge than necessary.

**Implemented:** Session commands, events, aggregate state, domain errors, application command
processing, read-model mapping, HTTP routes, WebSockets, setup, infrastructure, and process
management now have the same internal boundaries as the Organisation slice. Role-safe customer,
owner, and merchant view construction moved from the aggregate into the read side. The aggregate
and its tests no longer import Cloudflare Worker transport types.

**Recommendation:** Start with modules rather than an immediate crate explosion:

- separate domain types/events from HTTP, realtime, and queue contracts;
- translate queue jobs from domain facts in the process manager;
- move `AuthError` HTTP mapping into the API adapter.

Trait ownership is otherwise mixed but often good: projector repository traits and
`EffectExecutor` are owned by their consumers, and the auth domain owns `JwksRepositoryTrait`.
Preserve that pattern. Narrow the generic event-store port so schema initialization, truncation,
projection scans, and aggregate append are not one broad interface.

### 8. Security boundaries are sound in principle but too stringly typed and verbose in logs

**Severity:** Medium  
**Type:** Security, privacy, maintainability

**Affected:** [`resolve_principal`](../apps/cloud/worker/src/organisation/authorization/principal.rs),
[`organisation command logging`](../apps/cloud/worker/src/organisation/http/routes/command.rs),
[`body_within_limit`](../apps/cloud/worker/src/ingress/api/middleware.rs), Nango webhook body
parsing, session snapshots

**Evidence:**

- Internal authority is recognized through a `user_id` string prefix.
- Durable Objects trust serialized `X-User-Info` supplied through internal bindings.
- Organisation commands are logged in full, including encrypted contact data, hashes, and
  potentially large catalog responses.
- Request limits trust an optional `Content-Length`; the public Nango webhook reads the complete
  body before parsing.
- Full session snapshots duplicate encrypted contact and resume material in every event.

The binding topology means no direct public privilege-escalation path through the internal prefix
was identified. This is defense-in-depth and future-proofing rather than evidence of a current
exploit.

**Recommendation:** Use a sealed
`ActorContext::{Owner, Customer, System(SystemCapability)}` created only by ingress adapters. Log
command type, aggregate ID, command ID, and outcome rather than the full payload. Enforce actual
decoded-body size on webhook and internal POST routes. Move sensitive delivery material to a
protected contact record referenced by events.

### 9. Durable Object scope is defensible, but internal cohesion and observability need work

**Severity:** Medium  
**Type:** Maintainability and operability; DO-splitting aspect is subjective

**Status:** Session cohesion resolved on 2026-07-17; observability remains open

The Organisation DO owns four aggregates, all read models, WebSocket publication, schema migration,
projection driving, and process management. This creates operational coupling and a potential
organisation-level hotspot, but the boundary is logically coherent: offers, Stripe configuration,
and owner inboxes share organisation authority.

The Session DO remains the right aggregate boundary.
[`haggle_session/mod.rs`](../apps/cloud/worker/src/haggle_session/mod.rs) is now a thin Durable
Object lifecycle adapter. Transport, authorization, command processing, read mapping, storage
setup, effect dispatch, and WebSockets are delegated to focused internal modules that mirror the
Organisation slice.

**Recommendation:** Retain the same two DO classes and measure per-organisation CPU, storage,
alarm duration, and projection lag before extracting another DO. Catalog processing is the most
likely future extraction candidate; negotiation sessions are already separated correctly.

Tracing has request/batch IDs, but they do not propagate through event metadata, effect records,
queue jobs, and result commands. Add structured `command_id`, `aggregate_id`, `event_sequence`,
`effect_id`, `session_id`, `attempt`, and projection-lag fields.

## Verification and testability

- `cargo test --workspace`: **133 passed**
- Worker, workflows, and auth WASM dry-run builds: **passed**
- Rust formatting check: **passed**
- WASM clippy: **failed** on one `unnested_or_patterns` warning in
  [`stripe_catalogs/read_model.rs`](../apps/cloud/worker/src/organisation/read_side/read_models/stripe_catalogs/read_model.rs)
- Root `npm test`: widget and web ran 25 passing tests, then Worker and auth integration suites
  failed to start because their packages declare `vitest` scripts without `vitest` or
  `@cloudflare/vitest-pool-workers` dependencies.

The domain tests are useful, especially for exact proposal replay and Stripe account identity.
Missing high-value tests are:

- a late counter/accept while effects fail;
- replay of committed V1 fixture files after schema changes;
- projection poison-event quarantine and rebuild;
- Session effect failure after each individual remote operation;
- eviction/reconstruction of both DOs;
- queue retry exhaustion and DLQ replay;
- ambiguous CreateOffer retry;
- disconnect committed before Checkout binding resolution.

The original review was read-only. The resolved status annotations above describe the later
implementation requested from that review.

## Phased remediation plan

### Phase 0: correctness guardrails

- [x] Enforce deadlines inside every participant command.
- [x] Expire locally before dispatching effects.
- [x] Change Checkout integration resolution to an aggregate-backed strong read.
- Add proposal-count limits.
- Stop logging full command payloads.
- Repair Worker/auth integration-test dependencies and the clippy failure.

### Phase 1: durable recovery

- [x] Replace the Session sequence checkpoint with a per-effect outbox.
- Add commerce and notification DLQs with consumers.
- Add projector reset/rebuild and effect replay operations.
- Ensure alarms explicitly reschedule while recoverable work remains.
- Publish lag, retry, failure, and DLQ metrics.

### Phase 2: event and concurrency hardening

- Add version-aware event decoding and upcasters.
- Commit historical replay fixtures.
- Introduce `append_batch` with expected stream version.
- Add durable command idempotency records and input hashes.
- Begin emitting fact-oriented V2 session events while retaining V1 replay.

### Phase 3: dependency cleanup

- Split domain values from API and messaging contracts.
- Move query/view mapping out of aggregates.
- Move Cloudflare response mapping out of the auth domain.
- Narrow ports and place them with their application consumers.
- Reassess the Organisation DO boundary only after observing real hotspot metrics.

## Suggested target structure

```text
packages/
  negotiation-domain/
    offer/
    session/
    stripe_connection/
    stripe_catalog/
    value_objects/
    events/

  control-plane-application/
    commands/
    queries/
    projections/
    process_managers/
    ports/
      aggregate_repository.rs
      outbox.rs
      clock.rs
      id_generator.rs
      active_stripe_connection.rs

  event-sourcing-core/
    envelope.rs
    decoder.rs
    upcasting.rs
    repository.rs
    snapshots.rs

  api-contracts/
    commands/
    queries/
    realtime/
    views/

  message-contracts/
    checkout.rs
    notifications.rs
    catalog.rs

apps/cloud/worker/src/
  transport/
    http/
    websocket/
  infrastructure/
    cloudflare_do/
    sqlite/
    queues/
    authentication/
  bootstrap/
  organisation_do.rs
  haggle_session_do.rs

apps/cloud/workflows/src/
  consumers/
  providers/
  result_commands/
```

Dependency direction should be:

```text
transport / workflows / Cloudflare infrastructure
                     |
                     v
          control-plane-application
                     |
                     v
            negotiation-domain
```

Adapters implement application-owned ports; the domain knows neither Cloudflare nor browser/queue
DTOs.

## Focused refactoring examples

### 1. Deadline guard

Replace lifecycle-only checks with a domain operation such as:

```rust
session.ensure_active_at(occurred_at)?;
```

It should validate the typed server timestamp against the stored deadline. The application should
first emit `Expired` when due, then reject the participant command as closed. This is a small
change with the highest immediate value.

### 2. Strong Stripe binding reader

Introduce an application-owned port:

```rust
trait ActiveStripeConnectionReader {
    fn load_active_binding(
        &self,
        organisation_id: &OrganisationId,
        connection_id: StripeConnectionId,
    ) -> Result<Option<ActiveStripeBinding>, Error>;
}
```

Implement it using the StripeConnection aggregate repository. Use the projection repository only
for dashboard queries.

### 3. Session effect outbox

Add a `session_effects` table keyed by deterministic IDs such as:

```text
{session_id}:{event_sequence}:notification:{recipient}
{session_id}:{event_sequence}:checkout
{session_id}:{event_sequence}:organisation-summary
```

Persist effect rows and the event-scan checkpoint together. Dispatch effects independently and
advance each effect through `PENDING -> DISPATCHED -> COMPLETED`, retaining failures for replay.
This removes duplicate cascades, prevents one destination from blocking others, and lets expiry
remain a local operation.
