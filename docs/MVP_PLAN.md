# Hackathon plan

## Build progress

Last updated: 2026-07-17

### Step 0: Copy and establish a green baseline

Status: Complete

- [x] Copied source tree and workspace manifests are present in the Lets Haggle repository.
- [x] Product, architecture, protocol, security, Stripe, UI, risk, and bootstrap plans have been read in full.
- [x] Keep the undeployed `apps/local` R&D application out of the repository and remove its stale Cargo workspace entry.
- [x] Confirm the source copy excludes generated output, installed dependencies, secrets, vendored mail-service source, and SearchCrucible Git history.
- [x] Reproduce the lockfile install with the documented Node and npm versions.
- [x] Run and record the cloud web typecheck.
- [x] Run and record the widget tests and build.
- [x] Run and record the control-plane unit tests after removing the stale `apps/local` workspace reference.
- [x] Run and record the auth-service tests.
- [x] Classify every baseline failure as environment setup, copied pre-existing behavior, or an intentional repository-scope repair.

The exact commands, tool versions, results, and any baseline repairs will be
recorded in [BUILD_WEEK_PROGRESS.md](BUILD_WEEK_PROGRESS.md). Product carving
starts only after this checklist is complete.

Step 0 completed on 2026-07-16.

### Step 1: Make the shell unmistakably Lets Haggle

Status: Complete

- [x] Replace visible product naming and page metadata in the judge path.
- [x] Replace the copied RAG navigation with Home, Haggles, and Offers plus an
      organisation Settings menu.
- [x] Establish Lets Haggle theme tokens and the Deal Spine visual signature.
- [x] Retain Clerk sign-in, onboarding, organization selection, islands, and runtime providers.
- [x] Center the copied widget surface and remove chat-first presentation from its start state.
- [x] Verify the cloud web and widget packages and record the results.

Step 1 completed on 2026-07-16. The copied RAG pages remain unlinked until their
backing code is removed in step 5. Internal package identifiers are also retained
until that cleanup so phase 2 begins from a verified build.

### Step 2: Build the Organisation offer vertical slice

Status: Complete

- [x] Add the shared offer command, query, configuration, and public-view contracts.
- [x] Add the Organisation-owned offer aggregate, command processor, and validation.
- [x] Add the synchronous offer projection and creator-scoped realtime queries.
- [x] Add self-routing offer identifiers and an aggregate-backed strong public read.
- [x] Wire one owner offer editor to the real command and query paths.
- [x] Verify the control plane and cloud web, then record the results.

Step 2 completed on 2026-07-16. Public reads load current offer state from the
routed Organisation Durable Object, while the dashboard uses a synchronous D1
projection and creator-scoped realtime subscriptions. Offer identifiers route
without a registry, and active, updated, or paused state is visible on the next
public request. Stripe account readiness remains in step 4, while the offer
contract already carries optional catalog references without exposing them in the
public view.

### Step 3: Build the customer entry and Session Durable Object

Status: Complete

- [x] Confirm the Session boundary, participant authorization, proposal protocol, notification, and UI requirements.
- [x] Add shared SessionRequest, HaggleSession, role-safe view, and notification-job contracts.
- [x] Add strong Organisation-side session authorization and owner inbox projection.
- [x] Adapt the copied Workspace Durable Object runtime into the HaggleSession slice.
- [x] Replace the widget preview path with gated session entry and the live customer negotiation dialog.
- [x] Add the owner negotiation route and email-link delivery through Workflows.
- [x] Verify two-party counter, reconnect, acceptance, resume, and expiry behavior.

Step 3 completed on 2026-07-16. The existing Workspace Durable Object code was
adapted in place through a focused HaggleSession slice, without copying the
repository or creating another application. Public IDs remain routing information
only. Customer actions require a session-scoped participant credential, while
owner actions require Clerk plus exact organisation and creator matches.

The implemented slice now freezes the authorized offer inside a dedicated Session
Durable Object, maintains the immutable proposal ledger and optimistic version,
publishes customer-safe and owner-safe snapshots, and projects the owner inbox back
through the Organisation alarm path. The widget issues origin-bound bootstrap
grants and scoped participant credentials without browser persistence. Workflows
decrypts customer contact data only for delivery, resolves a verified Clerk owner
address, uses stable provider idempotency keys, and records the accepted or
attention delivery state back into the Session aggregate. Resume GET requests are
side-effect free; the same-site confirmation POST consumes the one-time secret and
rotates the participant token version. Session initialization updates the owner
inbox without email, while a customer counter sends the owner an actionable alert.

Architecture hardening completed on 2026-07-17 makes the stored deadline
authoritative in every participant decision, runs expiry before alarm-driven
external work, persists and retries each Session effect independently, and resolves
authorization-sensitive Stripe integration state from the aggregate rather than
the owner-facing projection.

The Session slice now follows the Organisation slice's module boundaries. Aggregate
state, commands, events, and errors are separated from application command
processing, read-model mapping, HTTP routes, WebSockets, setup, infrastructure,
and process management. The Durable Object module is limited to Cloudflare
lifecycle coordination. This was a source-only refactor with no schema migration
or compatibility path.

The exit condition is covered by a real Workers integration scenario that creates
and freezes an offer, initializes the Session through the Organisation alarm,
reconnects both participants between counters, accepts the exact proposal hash,
and observes the agreed owner projection. Domain tests separately cover replay,
single-use resume rotation, resume expiry, and session expiry. Desktop and mobile
visual checks cover the live customer negotiation surface.

### Step 4: Add Stripe Checkout and agreement handoff

Status: In progress

- [x] Confirm Stripe App OAuth, merchant payment ownership, idempotency, agreement API, and UI requirements.
- [x] Extend the shared Stripe client, frozen Checkout job, and merchant agreement contracts.
- [x] Add the Session Checkout preparation, ready, handoff, and attention lifecycle.
- [x] Create merchant-account Checkout through Nango with stable internal and Stripe idempotency keys.
- [x] Expose the immutable agreement through a merchant-scoped authenticated endpoint.
- [x] Connect customer and owner Checkout preparation, ready, handed-off, and attention states.
- [x] Add Stripe App OAuth authorization and signed Nango lifecycle callbacks.
- [x] Synchronize Product and Price snapshots on authorization and owner refresh.
- [x] Replace raw Stripe identifiers with server-resolved account and catalog selection.
- [x] Make Product and Price the first Offer decision and derive Stripe-owned details atomically.
- [x] Route frozen Checkout form requests and idempotency headers through Nango.
- [ ] Verify duplicate jobs and button presses produce one logical Checkout and both integration modes reproduce the exact agreement.

The first Phase 4 vertical slice is implemented and locally verified. Offer
activation now requires an explicit Checkout mode. Stripe-hosted offers freeze the
connected account, Product references, negotiated minor amounts, merchant return
routes, agreement identity, and one stable Checkout attempt into a commerce job.
Workflows resolves the current Nango binding, verifies it still points at the
frozen merchant account, creates Checkout with inline `price_data`, and reports
only ready or attention state back to the Session DO. Merchant-managed offers
stop at the same immutable agreement without creating Checkout.

The customer widget and owner desk expose the sealed total, agreement identity,
terms hash, and role-safe Checkout state without claiming payment. A
merchant-scoped bearer credential can retrieve the exact agreement manifest, with
missing, wrong, and cross-organisation access sharing the same not-found response.

The Nango Stripe App authorization flow, synchronized Product and Price catalog,
owner selector, server-side snapshot resolution, and Nango Checkout transport are
implemented. The phase remains open only for a credentialed Stripe sandbox
exercise that deliberately repeats the same queue job and proves one logical
Checkout for one-time and recurring agreements. Activation remains a trusted
callback-only transition, and reauthorization cannot switch the verified Stripe
account. New Offer creation now starts from the imported Product and Price. That
first choice derives the Offer name when blank, currency, cadence, immutable
amount, policy bounds, and connection before the merchant configures
negotiability.

### Follow-on: Make Offer installation copy-pasteable

Status: Complete

- [x] Add an Offer-specific installation route from the active Offer review.
- [x] Generate a floating-button snippet with the exact public Offer ID.
- [x] Support one shared loader plus every active Offer ID for multi-offer pages.
- [x] Show exact allowed origins, activation state, CSP sources, and a publish check.
- [x] Install the loader once in the standalone Northline demo and group its three Offer ID placeholders.
- [x] Verify the owner page at desktop and mobile widths and run the focused web checks.

This slice completed on 2026-07-21. It does not deploy the owner app, widget, or
standalone demo site.

## Goal

Ship one polished, undeniable end-to-end result:

1. An owner signs in with Clerk and configures a real Stripe-backed offer.
2. The owner installs or previews a Lets Haggle button.
3. A customer opens a centered trading dialog, enters an email, and passes the
   existing Turnstile gate.
4. A strongly consistent active session immediately appears in the owner inbox,
   sends an authenticated owner link, and emails the customer a resume link.
5. Customer and owner exchange complete product and price proposals in realtime.
6. One party accepts the other's exact proposal.
7. Lets Haggle creates Stripe Checkout from that immutable agreement.
8. The customer opens merchant-owned Checkout, or the merchant retrieves the same
   agreement for its own payment flow. Lets Haggle never claims payment completion.

Everything that does not strengthen that story is secondary.

## Delivery strategy

Copy the SearchCrucible cloud application into a separate project, prove the copied
baseline still builds, and then carve it into Lets Haggle. Preserve working code
until the replacement vertical slice is demonstrably better. The detailed package
map and pruning order are in [BOOTSTRAP_PLAN.md](BOOTSTRAP_PLAN.md).

The hackathon keeps:

- the hybrid Cargo and npm workspace
- Astro SSR dashboard and custom React islands
- Clerk middleware, organizations, and auth service
- typed API facade, TanStack Query, and realtime clients
- Rust CQRS and event-sourcing layout
- Durable Object schema, alarms, projectors, process manager, and effect ledger
- hibernatable WebSocket protocol
- widget loader, build, exact origin checks, and Turnstile
- Stripe client foundation and webhook signature verifier
- tested feedback, security header, and error-state components

Do not replace these with new frameworks during the hackathon.

## Must ship

### Owner

- Clerk sign-in
- one creator-owned offer
- one Stripe connected test account or a pre-provisioned connected demo account
- select a small Stripe product catalog
- configure baseline quantities and prices
- choose which products and amounts are negotiable
- exact allowed origin
- embed preview and active or paused state
- live owner inbox and actionable counter notification with a session route
- accept, counter, or decline

### Customer

- accessible launcher
- centered dialog with a strong trading-table identity
- email entry using the copied lazy Turnstile gate
- immediate session access with a scoped customer token
- transactional customer resume link
- baseline offer and exact totals
- remove optional items and change permitted prices or quantities
- short proposal note
- realtime turns with reconnect
- immutable agreement review
- Stripe-hosted Checkout
- explicit handoff to the merchant-owned payment flow
- authenticated agreement retrieval for merchant-managed Checkout

### Platform

- offer aggregates inside the Organisation DO, routed by self-routing `offer_id`
- Session DO addressed directly by `session_id`
- creator-only Clerk authorization
- event-sourced offers and session proposal ledger
- optimistic session version and command idempotency
- hibernatable WebSockets
- customer resume, owner notification, and Checkout queues
- signed Nango authorization lifecycle verification and explicit Stripe catalog
  synchronization
- merchant-scoped immutable agreement API
- structured demo diagnostics

## Deliberately defer

- customer interviews and broad market validation
- AI-generated or autonomous counteroffers
- behavioural or profile-based pricing
- team roles and ownership transfer
- Slack, SMS, push, CRM, and production notification preferences
- multi-currency and localized merchant terms
- physical goods, inventory, shipping, and returns
- existing subscription changes and proration
- Stripe billing meters and negotiated overage Price creation
- promotion codes and coupon stacking
- free-form chat and attachments
- transaction application fees
- public offer marketplace
- broad analytics, reporting, and cross-offer D1 projections
- self-serve recovery tooling for every integration failure
- customer email verification and higher-assurance identity checks

Keep the underlying invariants production-quality. Defer breadth, not correctness
on authorization, explicit unverified-contact labelling, acceptance, or money.

## Build order

### 0. Copy and establish a green baseline

- Create the separate Lets Haggle repository from the SearchCrucible tree without
  generated output, dependencies, secrets, or Git metadata.
- Keep the original package layout and names temporarily.
- Install with the existing lockfiles and toolchain pins.
- Run the copied cloud web typecheck, widget tests, control-plane unit tests, auth
  tests, and relevant build commands.
- Record the exact green command set before deleting anything.

Exit when failures are understood as environment setup or pre-existing behavior,
not mysterious consequences of the copy.

### 1. Make the shell unmistakably Lets Haggle

- Replace product name, metadata, routes, theme tokens, and app shell.
- Retain Clerk sign-in, onboarding, organization routing, islands, feedback states,
  query provider, and websocket runtime.
- Remove dashboard navigation to RAG screens before removing their backing code.
- Create Home, Haggles, and Offers as primary navigation. Home owns the
  non-dismissable first Stripe connection and catalog-import requirement.
  Keep later organisation-wide Stripe maintenance in Settings and Offer-specific
  setup inside an Offer.
- Center the copied widget panel and establish the mirrored offer-table signature.

Exit when there are no visible SearchCrucible strings or dead navigation in the
judge path.

### 2. Build the Organisation offer vertical slice

- Add an `offer` aggregate, command processor, projector, and read model inside the
  copied Organisation DO.
- Add `CreateOffer`, `UpdateOffer`, `ActivateOffer`, `PauseOffer`, and `GetOffer`.
- Store owner, allowed origins, catalog snapshot, policy, and config version
  in the Organisation DO's offer aggregate.
- Make `offer_id` encode the non-secret organisation route and random offer token,
  then remove every Offer KV or registry assumption.
- Reuse sync projection and typed realtime query patterns.
- Wire one dashboard editor to the real commands and queries.

Exit when updating or pausing an offer is immediately reflected by a strong public
read from another request.

### 3. Build the customer entry and Session DO

- Copy the Workspace DO runtime into a narrow haggle-session slice before
  simplifying it.
- Reuse the widget loader, build, origin parser, CORS behavior, Turnstile
  client, Siteverify code, and tests.
- Replace the Ask query with `RequestHaggleSession`.
- Add email-link delivery through the stripped Workflows Worker.
- Implement immediate Session DO initialization, scoped customer token, initial
  baseline proposal, turns, immutable proposal snapshots, and expiry.
- Reuse hibernatable WebSockets and exact snapshot publication.
- Add the Clerk-protected owner notification route.

Exit when two browsers can reliably counter and accept after disconnecting and
reconnecting.

### 4. Add Stripe Checkout and agreement handoff

- Install a Stripe App into the merchant's existing account with OAuth 2.0
  through Nango.
- Synchronize the merchant's Products and Prices after authorization and whenever
  an owner requests a refresh.
- Adapt the copied Stripe HTTP client to use the Nango proxy and merchant OAuth
  credentials, with inline Checkout `price_data`.
- Accept only Nango's signed authorization lifecycle callback. Catalog freshness
  comes from explicit synchronization, and merchant payment events remain outside
  Lets Haggle state.
- Create Checkout in the Workflows Worker from the frozen agreement only.
- Store Stripe and internal idempotency keys.
- Put only opaque agreement identity, version, and terms hash in Stripe metadata.
- Expose the frozen agreement through merchant-scoped authentication so an owner
  can use Lets Haggle Checkout or build its own payment flow.
- Stop Lets Haggle state at Checkout ready or handed off. The merchant owns payment
  webhooks, fulfilment, refunds, disputes, and subscription lifecycle.
- Keep OAuth credentials in Nango and store only the verified account and Nango
  connection identifiers in Organisation state.

Exit when repeated queue jobs and button presses still create one logical Checkout,
the merchant can retrieve the exact accepted agreement, and no redirect or browser
input can claim payment completion.

### 5. Remove dead code and polish the demo

Status: Complete. The code and workspace carve is complete, active packages have
Lets Haggle identities, and the deterministic local negotiation path is green.
Desktop and mobile browser captures passed, and the optional delayed-notification
rehearsal demonstrates that a return-email issue does not block negotiation. The
unused owner-handle registry and its slug-only onboarding step have also been
removed in favor of Clerk organization identity.
Detailed progress and verification results are recorded in
`docs/BUILD_WEEK_PROGRESS.md`.

- Delete RAG pages, commands, queries, aggregates, queues, bindings, packages, and
  dependencies that are no longer reachable.
- Rename packages and deployables only after the remaining build is green.
- Test the exact judge path on a clean browser and mobile viewport.
- Remove console noise, placeholder copy, dead buttons, layout jumps, and unexplained
  waits.
- Add deterministic demo seed data and a one-command local or preview start.
- Rehearse recovery from one deliberately shown disconnect or delayed notification.

Exit when the copied origin is invisible in the experience but still obvious in
the reliability of the implementation.

### 6. Expand the demo into a full local product rehearsal

Status: Planned. The current deterministic widget rehearsal proves the customer
states but does not exercise the owner application, two-party realtime flow,
event-sourced seed, or Checkout transport. The replacement design is specified in
`docs/LOCAL_DEMO_PLAN.md`.

- Replace the floating launcher with a merchant-owned inline `Haggle with me`
  entry on a complete pricing page.
- Run the real owner desk, control plane, Durable Objects, Workflows queues, and
  Widget Worker without secrets or sign-up.
- Simulate Clerk, Turnstile, Nango, Stripe, and email only at their external
  boundaries.
- Seed Stripe history, catalog, Offers, and example Haggles through commands and
  integration-result paths.
- Complete one manual customer and owner proposal exchange through realtime.
- Build the local Checkout mirror from the frozen agreement.
- Add separate first-run and recovery rehearsals without delaying the primary
  judge path.
- Prove the full path makes no external network requests and works twice from a
  clean start.

Exit when `npm run demo` starts the complete environment, the three-minute judge
path is obvious without narration, and the same product components and domain
transitions remain valid for a live deployment.

## The Pete test

The architecture will mostly be invisible to a judge. The result must make it
obvious that the architecture is doing useful work.

- The first meaningful screen appears immediately.
- The product can be understood without narration.
- The mirrored trading layout is distinctive at a glance.
- There is one clear primary action in every state.
- Money uses stable tabular figures with no total jump or rounding surprise.
- Both browsers update in realtime.
- Refreshing either browser loses nothing.
- Owner auth blocks a copied session URL in another account.
- The accepted proposal cannot be edited.
- Checkout opens quickly with the exact sealed deal and hands the customer to the
  merchant-owned payment flow without a false payment claim.
- No SearchCrucible copy, generic dashboard residue, lorem ipsum, disabled control,
  console exception, or unexplained spinner appears in the judge path.

If forced to choose, cut a secondary page before compromising this path.

## Test matrix for the vertical slice

Automate or rehearse:

- wrong origin and missing origin
- expired or replayed Turnstile token
- one submitted email creating one active session without an owner email
- one customer counter creating one owner notification
- resume-link replay, expiry, scanner prefetch, and participant-token rotation
- delayed or rejected customer email not blocking negotiation
- wrong Clerk organization and right user
- right organization and wrong user
- offer paused between dialog load and submit
- simultaneous counter and accept
- duplicate command after lost response
- customer and owner WebSocket reconnect
- required item removal and price-bound rejection
- checked total arithmetic and currency exponent
- Checkout job delivered repeatedly
- Stripe timeout after remote creation
- wrong connected account, Product, environment, amount, and return route
- merchant agreement request with a missing, wrong, or cross-organisation credential
- Checkout return parameters attempting to claim payment completion
- page refresh in every visible state

Property tests are valuable for proposal totals, policy validation, event replay,
and state-machine transitions. Preserve the copied repository's unit and type
checks alongside these new tests.

## Hackathon go or no-go gates

Do not put live money through the demo. For a Stripe test-mode demo, require:

- server can reproduce the displayed agreement from its event stream
- no client field can alter Checkout amount or connected account
- customer participant-token and owner Clerk authorization are independently tested
- offer reads and activation are strongly consistent
- one agreement cannot produce two logical Checkout Sessions
- merchant agreement access is scoped and returns only the frozen accepted version
- no Stripe redirect or merchant callback can create a paid state
- final review clearly states recurring amount and interval
- exact allowed-origin checks fail closed
- the full path works twice in a row from a clean browser

## If time runs short

Cut in this order:

1. self-serve Stripe Connect onboarding, use a seeded connected test account
2. multiple offers per owner
3. annual billing
4. self-serve merchant integration-key management, use a seeded scoped key
5. customer turn-reminder email, retain actionable owner counter notifications
6. advanced origin editor, seed one exact origin

Do not cut:

- strongly consistent Organisation-owned offer state
- immediate owner inbox entry and authenticated join link
- scoped customer participant authorization independent of the contact email
- explicit unverified-contact labelling
- exact creator authorization
- immutable proposal versions
- server-computed totals
- Stripe idempotency and merchant-scoped agreement retrieval
- the distinctive, polished customer and owner negotiation views
