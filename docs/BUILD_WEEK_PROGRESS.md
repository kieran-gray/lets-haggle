# Build week progress

Last updated: 2026-07-17

## Planning

Planning done in Codex Session: 019f6a12-aa4f-7860-aa3e-5466744a3528
Implementation done in Codex Session: 019f6a84-77e3-77d0-aa95-55a63d5a3659

## MVP step 0: Copy and establish a green baseline

Status: In progress

### Environment

| Tool    | Version |
| ------- | ------- |
| Node.js | 22.21.0 |
| npm     | 10.9.4  |
| Cargo   | 1.95.0  |
| rustc   | 1.95.0  |

The repository has one local `baseline` commit and no configured Git remote. No
generated output, installed dependency tree, secret-like file, or
`services/mail-service` source is tracked. Seven ignored environment files and one
generated copy were removed from Lets Haggle without reading their contents. A
follow-up scan found no `.env`, `.dev.vars`, private-key, or certificate files.
Ignored build and dependency caches created by baseline commands remain local and
are not source.

The planned root `rust-toolchain.toml` is not present in the SearchCrucible source.
The installed Rust toolchain is recorded above so baseline results remain
reproducible.

The undeployed `apps/local` R&D application is intentionally outside the Lets
Haggle repository. Its stale root Cargo workspace entry was removed after it
blocked Cargo metadata.

### Command log

| Command                                                          | Result                       | Notes                                                                                                                                                                                                                                                              |
| ---------------------------------------------------------------- | ---------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `npm ci`                                                         | Passed                       | Installed 925 packages from `package-lock.json`. The sandboxed attempt could not execute the esbuild postinstall binary; the same command passed outside the sandbox. npm reported 13 known dependency vulnerabilities already represented by the copied lockfile. |
| `npm run typecheck --workspace=web`                              | Passed                       | Astro checked 239 files with 0 errors and five existing TypeScript hints. The first run exposed copied environment files; the clean-tree rerun is recorded below.                                                                                                  |
| `npm run test --workspace=search-crucible-widget`                | Passed                       | 4 files and 35 tests passed.                                                                                                                                                                                                                                       |
| `npm run build --workspace=search-crucible-widget`               | Passed                       | Produced the copied split bundle: 4.67 KB loader, 30.26 KB lazy app, and the JetBrains Mono font asset.                                                                                                                                                            |
| `npm run test:unit --workspace=search-crucible-cloud-worker`     | Passed after baseline repair | The first run was blocked by the stale `apps/local` workspace entry. After removing that entry, all 303 control-plane unit tests passed.                                                                                                                           |
| `npm run test --workspace=search-crucible-auth-service -- --run` | Passed                       | 1 file and 15 integration tests passed. The copied script defaults to Vitest watch mode, so `--run` is required for a deterministic one-shot check. The Workers test runtime requires localhost permission outside the sandbox.                                    |
| `npm run test:unit --workspace=search-crucible-auth-service`     | Passed                       | All 64 Rust unit tests passed against source.                                                                                                                                                                                                                      |
| `npm run typecheck --workspace=search-crucible-widget`           | Passed                       | TypeScript completed with no diagnostics.                                                                                                                                                                                                                          |
| `cargo metadata --no-deps --format-version=1`                    | Passed                       | Cargo resolves 13 workspace members after the intentional removal of `apps/local`.                                                                                                                                                                                 |
| Clean-tree `npm run typecheck --workspace=web`                   | Passed                       | The result remained 0 errors and five hints after copied environment files were removed. The expected missing `CLERK_SECRET_KEY` warning confirms no local secret was loaded.                                                                                      |
| Wrangler JSONC Prettier check                                    | Passed                       | Production and development configs are formatted, and no hyphenated `search-crucible` deployment identifier remains.                                                                                                                                               |

Dependency upgrades and audit remediation are intentionally deferred until the
unchanged copied baseline is measured.

### Baseline issue classification

- Environment only: the sandbox blocked esbuild postinstall execution and the
  Workers test runtime's localhost listener. The same commands passed with the
  required execution permissions.
- Copied behavior: the auth `test` script enters watch mode unless `--run` is
  supplied; Astro reports five non-blocking TypeScript hints; the Workers test
  runtime falls back from compatibility date `2025-11-25` to `2025-09-06`.
- Dependency baseline: npm reports 13 known vulnerabilities from the copied
  lockfile. Dependency remediation is deferred so step 0 measures the unchanged
  dependency graph.
- Repository-scope repair: the intentionally omitted `apps/local` application was
  still listed in `Cargo.toml`; its stale member entry was removed. The subsequent
  Cargo test pruned that application's unreachable dependencies from `Cargo.lock`.
- Credential hygiene: copied environment files were removed without inspection,
  and the clean-tree web typecheck still passes.
- Deployment isolation: production and development worker, service, queue,
  bucket, gateway, and dispatch identifiers now use `lets-haggle`. Existing
  Cloudflare resource IDs and `searchcrucible.com` routes still require separate
  Lets Haggle replacements, so deployment remains prohibited in `AGENTS.md`.

No unexplained baseline failure remains. MVP build-order step 1 may begin from
this recorded state.

## MVP step 1: Make the shell unmistakably Lets Haggle

Status: Complete

### Direction

The retained cloud dashboard is being reshaped into an owner negotiation desk.
Its primary navigation is limited to Home, Haggles, and Offers, with
organisation-wide controls in the bottom Settings menu and Offer-specific setup
kept inside an Offer. The defining visual is the Deal Spine: two mirrored offer
trays meeting at a strong central agreement line. The palette uses warm paper,
charcoal, mineral blue, muted brass, bottle green, and kiln rust.

The existing Clerk boundary, organization selection, custom islands, feedback
states, query provider, and websocket runtime remain in place. Copied RAG routes
will stay unlinked until their backing code is removed in step 5.

### Progress

- [x] Audit the copied cloud shell, onboarding flow, route middleware, theme, and widget entry surface.
- [x] Define the Lets Haggle interface direction and judge-path route map.
- [x] Implement the new shell and primary pages.
- [x] Apply the Lets Haggle theme and metadata.
- [x] Center the widget and add the Deal Spine start state.
- [x] Run focused checks and audit visible SearchCrucible references in the judge path.

### Implementation

- The signed-in shell now exposes Home, Haggles, and Offers as primary navigation
  with a bottom Settings menu. Workspace switching, RAG navigation,
  documentation search, usage panels, and workspace creation controls were
  removed from the shell without deleting their backing code.
- Root and organization changes route owners to Home. New product sections bypass
  copied workspace routing while Clerk protection and onboarding remain in place.
- Home, Haggles, and Offers establish the owner desk. Stripe Settings later reused
  the retained organisation-settings pattern. The shared Deal Spine component
  mirrors the owner baseline and customer proposal around one exact agreement
  line.
- The light and dark themes now use warm paper or charcoal with mineral blue,
  muted brass, bottle green, and kiln rust. Lets Haggle naming, favicon, auth
  layout, consent copy, theme storage keys, and page metadata replace the copied
  presentation in the judge path.
- The widget launcher now exposes `window.LetsHaggle` and `data-lh-*` attributes,
  derives its endpoint from the embed script, opens a centered offer preview, and
  uses the Deal Spine at desktop and narrow widths. The copied streaming and
  Turnstile code remains available behind the new start state for later reuse.
- The project-local interface system was updated to record the new direction and
  prevent later work from reverting to the copied RAG design.

### Verification

| Command or check                                           | Result                  | Notes                                                                                                                                                  |
| ---------------------------------------------------------- | ----------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `npm run typecheck --workspace=web`                        | Passed                  | Astro checked 244 files with 0 errors and the same five non-blocking hints as the recorded baseline.                                                   |
| `npm run test --workspace=web`                             | Passed                  | 11 files and 68 tests passed, including the new primary-route assertions.                                                                              |
| `npm run lint:check --workspace=web`                       | Passed with one warning | 0 errors. The copied `BillingActions.tsx` hook dependency warning remains unchanged.                                                                   |
| `npm run build --workspace=web`                            | Passed                  | The server build and Pagefind postbuild completed. Missing local Clerk secrets and copied dependency bundle notices remain expected baseline warnings. |
| `npm run typecheck --workspace=search-crucible-widget`     | Passed                  | TypeScript completed with no diagnostics.                                                                                                              |
| `npm run test --workspace=search-crucible-widget -- --run` | Passed                  | 4 files and 35 tests passed.                                                                                                                           |
| `npm run build --workspace=search-crucible-widget`         | Passed                  | Built the 4.78 KB loader, 33.63 KB lazy app, and the existing font asset.                                                                              |
| Desktop and 420px local widget previews                    | Passed after two fixes  | Visual checks caught and resolved the inherited visible composer and forced mobile viewport height.                                                    |
| Judge-path brand, navigation, punctuation, and diff audit  | Passed                  | No visible SearchCrucible string, RAG navigation label, dead primary link, em dash, en dash, or whitespace issue remains.                              |

The focused brand audit still sees `@searchcrucible/ask-stream` as an internal
package identifier. Package and deployable renames remain deliberately deferred
to step 5. Copied RAG pages are still reachable only by direct legacy URLs and are
not part of the primary experience. No deployment or remote-resource command was
run; the resource-isolation warning in `AGENTS.md` remains in force.

## MVP step 2: Build the Organisation offer vertical slice

Status: Complete

### Direction

Offers are creator-owned aggregates inside the Organisation Durable Object. A
self-routing public identifier selects the organisation directly, without a KV
registry. Owner screens use a synchronous D1 projection and typed realtime query.
The public configuration endpoint reads current aggregate state so updates and
pauses are visible across requests before the alarm-driven projection catches up.

### Progress

- [x] Confirm the offer lifecycle, routing, authorization, projection, and public-read boundaries.
- [x] Add shared offer contracts and identifiers.
- [x] Add the aggregate and Organisation command path.
- [x] Add projections, queries, realtime invalidation, and public routing.
- [x] Connect the Offer Workbench to the live API.
- [x] Run focused verification and record the results.

### Implementation

- Shared contracts now cover create, replace, activate, pause, list, detail, full
  offer configuration, and a deliberately reduced public view. The self-routing
  `offer_id` contains the non-secret organisation route and a random 128-bit token.
- The Organisation Durable Object owns the event-sourced offer aggregate. Commands
  enforce creator ownership, optimistic configuration versions, lifecycle rules,
  checked money arithmetic, item policy bounds, origins, and terms.
- Alarm projection writes an offer read model to D1. Dashboard list and detail
  queries are creator-scoped, participate in the existing realtime subscription
  protocol, and never depend on public identifiers for authorization.
- `GET /api/v1/public/offers/:offer_id` routes directly to the owning Organisation
  Durable Object and loads the current aggregate. Its response omits owner data,
  private negotiation bounds, allowed-origin policy, and Stripe identifiers.
- The Offer Workbench is backed by the real command and query APIs. It edits the
  complete versioned configuration, presents catalog snapshots and policy controls,
  previews the Deal Spine, and exposes activate or pause controls with realtime
  synchronization.
- The Workers integration harness now uses the copied Lets Haggle service names and
  current auth boundary. Its lifecycle test creates and activates an offer, reads
  version 1 publicly, updates and reads version 2 on the next request, then pauses
  it and observes that the next public request is unavailable.

Stripe connection readiness is intentionally left to step 4. Optional Stripe
catalog references are already part of the private configuration, so adding that
gate will not require changing the offer event stream or public response shape.

### Verification

| Command or check                                                           | Result                  | Notes                                                                                                                                                  |
| -------------------------------------------------------------------------- | ----------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `cargo test -p search-crucible-cloud-core -p search_crucible_cloud_worker` | Passed                  | All 94 shared-contract tests and 310 control-plane tests passed.                                                                                       |
| `npm run lint --workspace=search-crucible-cloud-worker`                    | Passed                  | The wasm-target clippy check completed with no diagnostics.                                                                                            |
| `npm run build --workspace=search-crucible-cloud-worker`                   | Passed                  | The release wasm build and Wrangler dry run completed without deploying.                                                                               |
| `npm run test --workspace=search-crucible-cloud-worker -- --run`           | Passed                  | The full integration file passed all 11 tests, including the strong public-read lifecycle.                                                             |
| `npm run typecheck --workspace=web`                                        | Passed                  | Astro checked 249 files with 0 errors and the same five non-blocking hints as the baseline.                                                            |
| `npm run test --workspace=web`                                             | Passed                  | 11 files and 68 tests passed.                                                                                                                          |
| `npm run lint:check --workspace=web`                                       | Passed with one warning | 0 errors. The copied `BillingActions.tsx` hook dependency warning remains unchanged.                                                                   |
| `npm run build --workspace=web`                                            | Passed                  | The server build and Pagefind postbuild completed. Missing local Clerk secrets and copied dependency bundle notices remain expected baseline warnings. |
| Rust, web, and worker format checks                                        | Passed                  | Source formatting and the final whitespace audit completed cleanly.                                                                                    |

No deployment or remote-resource command was run. Existing copied Cloudflare IDs
and SearchCrucible routes still make deployment prohibited until they are replaced.

## MVP step 3: Build the customer entry and Session Durable Object

Status: Complete

### Direction

The existing Workspace Durable Object runtime is the source for a narrow
HaggleSession slice. Each session freezes the strongly authorized offer version,
serializes complete proposal snapshots, publishes separate customer and owner
views, and treats public identifiers as routing information only.

The customer entry keeps the copied Shadow DOM widget as the documented hackathon
fallback. It reuses exact origin checks and first-interaction Turnstile execution,
then exchanges the accepted request for a scoped participant credential. The
customer and owner surfaces both keep the current proposal and Deal Spine as the
focal commercial decision.

### Progress

- [x] Read and confirm the Phase 3 architecture, event flow, protocol, security, UI, and package boundaries.
- [x] Add the shared session and notification contracts.
- [x] Add Organisation-side request authorization and owner inbox state.
- [x] Add the event-sourced HaggleSession Durable Object and realtime views.
- [x] Connect the widget and owner negotiation surfaces.
- [x] Add notification workflow delivery and resume exchange.
- [x] Run the Phase 3 exit-condition test and record verification.

### Implementation

The control plane now has a dedicated Session Durable Object with event replay,
turn ownership, complete proposal snapshots, exact-version acceptance, command
idempotency, expiry alarms, role-safe realtime snapshots, and persisted effect
ledger entries. The customer entry binds grants to exact origins and keeps participant
credentials in memory. The owner uses a real projected inbox and Clerk-protected
session room. Initial session effects queue the customer return email while the
owner inbox updates without email; a customer counter queues the actionable owner
alert. Provider results return as internal Session commands. Customer return links
require an explicit confirmation POST before the secret is consumed and the
participant token version rotates.

Post-review hardening on 2026-07-17 made stored absolute deadlines authoritative
inside participant commands, moved local expiry ahead of alarm-driven external
work, and replaced the Session-wide effect checkpoint with independently retryable
persisted effects matching the Organisation process-manager pattern. Internal
Stripe integration resolution now reads the current StripeConnection aggregate;
dashboard lists remain projection-backed.

The same pass reorganized the complete HaggleSession slice around the established
Organisation layout. Domain aggregate state, commands, events, and errors,
application command processing, read-model mapping, HTTP routes, WebSockets,
setup, infrastructure, and process management now have explicit modules. The
Durable Object is a thin lifecycle coordinator. No schema migration or
backwards-compatibility path was added.

Bootstrap grant identities are deterministic, so concurrent use routes to one
SessionRequest aggregate. Retries with fresh encryption nonces are idempotent only
when the contact and resume hashes still match. Session initialization confirmation
is emitted from the Session's persisted effect path, avoiding an Organisation
self-call from inside its own alarm. Closed-session and expiry summaries use the
same checkpointed path back to the owner inbox.

The Workers integration project uses serial shared storage because the installed
Workers pool's per-test SQLite snapshotter cannot close a Session WAL reliably
after cross-Durable-Object alarm traffic. Test cases continue to use distinct
generated offer identifiers and explicit session state assertions.

### Verification

| Command or check                                                                                                                                                      | Result                  | Notes                                                                                                                                                                                |
| --------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `cargo test -p search-crucible-cloud-core`                                                                                                                            | Passed                  | All 94 shared-contract tests passed.                                                                                                                                                 |
| `cargo test -p search_crucible_cloud_worker -p search_crucible_cloud_workflows_worker`                                                                                | Passed                  | All 318 control-plane tests and 191 workflow tests passed, including exact-term acceptance, resume rotation and replay rejection, expiry, encryption-envelope, and email escaping.   |
| `cargo clippy -p search-crucible-cloud-core -p search_crucible_cloud_worker -p search_crucible_cloud_workflows_worker --target wasm32-unknown-unknown -- -D warnings` | Passed                  | Shared contracts and both Rust Workers pass strict wasm-target clippy.                                                                                                               |
| `npm run build --workspace=search-crucible-cloud-worker`                                                                                                              | Passed                  | The current Rust source compiled to release WASM and Wrangler completed its dry run without deploying.                                                                               |
| `npm test --workspace=search-crucible-cloud-worker -- --run`                                                                                                          | Passed                  | All 12 integration tests passed. The Phase 3 scenario covers initialization effects, two-party counters, participant reconnects, exact-hash acceptance, and agreed inbox projection. |
| `npm run typecheck --workspace=search-crucible-widget`                                                                                                                | Passed                  | TypeScript completed with no diagnostics.                                                                                                                                            |
| `npm test --workspace=search-crucible-widget`                                                                                                                         | Passed                  | 5 files and 39 tests passed, including exact-origin entry, encrypted contact data, deterministic concurrent grant routing, replay rejection, and scanner-safe resume confirmation.   |
| `npm run build --workspace=search-crucible-widget`                                                                                                                    | Passed                  | Built `embed.js`, the lazy negotiation app, `resume.js`, and the existing font asset.                                                                                                |
| `npm run typecheck --workspace=web`                                                                                                                                   | Passed                  | Astro checked 253 files with 0 errors and the same five non-blocking hints as the baseline.                                                                                          |
| `npm test --workspace=web -- --run`                                                                                                                                   | Passed                  | 11 files and 68 tests passed.                                                                                                                                                        |
| `npm run lint --workspace=web`                                                                                                                                        | Passed with one warning | 0 errors. The copied `BillingActions.tsx` hook dependency warning remains unchanged.                                                                                                 |
| `npm run build --workspace=web`                                                                                                                                       | Passed                  | The server build and Pagefind postbuild completed. Missing local Clerk credentials and copied dependency bundle notices remain expected warnings.                                    |
| Desktop and mobile customer negotiation previews                                                                                                                      | Passed after one fix    | Visual checks caught and resolved joined Required labels; the Deal Spine, money columns, controls, and narrow layout now remain legible.                                             |
| Rust and changed TypeScript formatting                                                                                                                                | Passed                  | Rustfmt and Prettier completed cleanly.                                                                                                                                              |

No deployment or remote-resource command was run. Existing copied Cloudflare IDs
and SearchCrucible routes still make deployment prohibited until they are replaced.

MVP step 3 completed on 2026-07-16.

## MVP step 4: Add Stripe Checkout and agreement handoff

Status: In progress: local implementation complete, credentialed sandbox gate pending

### Direction

Checkout is an integration effect of the frozen Session agreement, never a
browser-authored payment request or a reread of mutable Offer state. The Session
aggregate owns the durable Checkout attempt. The approved merchant self-service
direction is a Stripe App installed into the merchant's existing account through
Nango OAuth 2.0. Workflows will create Checkout through that merchant connection
under the existing stable Stripe idempotency key.

The merchant owns payment webhooks, fulfilment, refunds, disputes, and subscription
lifecycle. Lets Haggle records Checkout preparation, readiness, handoff, and
attention only. It also exposes the immutable accepted agreement through a
merchant-scoped authenticated endpoint for owners that prefer to create their own
payment flow. Redirect parameters remain navigation only and cannot claim payment.

### Progress

- [x] Read and confirm the Phase 4 Stripe, event flow, security, protocol, UI, and package boundaries.
- [x] Confirm Stripe App authorization plus merchant-owned payment lifecycle as the responsibility boundary.
- [x] Extend Stripe, Checkout, and authenticated agreement contracts.
- [x] Add the Session Checkout preparation and handoff lifecycle.
- [x] Add the Nango-proxied Checkout workflow and merchant-scoped agreement route.
- [x] Connect role-safe Checkout states to the customer and owner surfaces.
- [ ] Run the Phase 4 exit-condition test and record verification.

### Implemented

- Added explicit `stripe_hosted` and `merchant_managed` Offer configuration with
  strict wire contracts and activation validation. No new Serde defaults silently
  infer a Checkout mode or agreement field.
- Added deterministic agreement identities, an immutable merchant agreement
  manifest, and Session-owned Checkout preparation, ready, and attention state.
- Added a frozen commerce queue job and Workflows consumer that resolves the
  current internal Stripe connection and creates Stripe Checkout through Nango.
  It uses inline Product `price_data`, agreement-only metadata, and a stable
  Stripe idempotency key.
- Added `GET /api/v1/agreements/{agreement_id}` with organisation-scoped merchant
  bearer credentials, constant-time comparison, and uniform not-found responses.
- Added owner configuration for Stripe-hosted or merchant-managed handoff, a
  sealed-agreement panel in the owner desk, and role-safe Checkout handoff in the
  widget. Neither surface exposes a paid state.
- Added the commerce queue bindings and required Nango and merchant-agreement
  secret declarations without deploying them. Lets Haggle does not hold a Stripe
  platform secret.

### Verification

| Gate                             | Result | Notes                                                                                                           |
| -------------------------------- | ------ | --------------------------------------------------------------------------------------------------------------- |
| Rust unit tests                  | Passed | 614 tests across `cloud-core`, `workers-shared`, the cloud Worker, and Workflows.                               |
| Rust wasm-target Clippy          | Passed | All four changed Rust packages pass with warnings denied.                                                       |
| Cloud Worker integration         | Passed | 12 tests against rebuilt WASM, including exact agreement retrieval plus missing and wrong merchant credentials. |
| Web tests                        | Passed | 68 tests.                                                                                                       |
| Widget tests                     | Passed | 39 tests.                                                                                                       |
| Web and widget type checks       | Passed | No errors. Existing repository hints remain outside the Phase 4 changes.                                        |
| Web lint                         | Passed | No errors. One existing hook dependency warning remains in `BillingActions.tsx`.                                |
| Worker and Workflows WASM builds | Passed | Both release Workers built locally.                                                                             |
| Web and widget builds            | Passed | Both production builds completed locally.                                                                       |
| Formatting and diff validation   | Passed | Rustfmt, targeted Prettier, and `git diff --check` completed cleanly.                                           |

No deployment or remote-resource command was run.

Phase 4 remains in progress only at the external validation boundary. The local
implementation now uses Nango authorization, Product and Price synchronization,
internal catalog selection, and Nango-proxied Checkout. The remaining exit work is
the credentialed Stripe sandbox idempotency exercise in
`BUILD_WEEK_DAY_2_PLAN.md`.

### Build week day 2: Stripe App integration

Date: 2026-07-17

Status: In progress

- [x] Record the Stripe App, Nango OAuth, manual catalog refresh, and
      merchant-owned webhook decisions.
- [x] Add shared Stripe connection contracts and deterministic organisation plus
      environment IDs.
- [x] Add the event-sourced Organisation `StripeConnection` aggregate.
- [x] Add command authorization, event decoding, projection, queries, and
      WebSocket invalidation.
- [x] Protect activation and failure commands as trusted callback-only
      transitions.
- [x] Cover idempotent initiation, duplicate activation, account mismatch,
      reauthorization, disconnect, and invalid replay.
- [x] Port Nango authorization and signed lifecycle callback handling.
- [x] Add initial and owner-requested Product and Price synchronization.
- [x] Replace manual Stripe identifiers with imported catalog selection.
- [x] Make Product and Price the first Offer decision and derive Stripe-owned details atomically.
- [x] Route frozen Checkout creation through the Nango connection.
- [ ] Exercise duplicate Checkout delivery with real Nango and Stripe sandbox credentials.

The local Day 2 implementation is complete. A connection record is stable per
organisation and sandbox or live environment. OAuth credentials and Nango
connection IDs do not enter browser contracts, Offer commands, or owner
projections. Reauthorization retains the verified Stripe account identity and
rejects a callback for a different account. Administrative browser requests
cannot forge connection activation or authorization failure.

Initial authorization starts a bounded Product and Price synchronization. Owners
can request another synchronization, and duplicate in-flight requests coalesce.
Home is now a real action-led owner screen rather than a readiness redirect.
Creating or selecting an organisation returns there. Until an active fixed
one-time, monthly, or yearly Price is imported, product-page routing returns to
Home and a SearchCrucible-style non-dismissable dialog owns environment choice,
OAuth, verification, and automatic import as one flow. The demo and production
product use this same path. Successful import is historical readiness, so a later
disconnect does not lock a returning owner out of existing Offers or Haggles.
Settings continues to own reconnect, refresh, and disconnect after setup.

The Offer workbench no longer repeats integration setup: its one composite query
automatically binds the active usable connection, and Product is the first Offer
stage. The first eligible Price derives the Offer name when blank, currency,
cadence, imported item, immutable amount, bounds, and Checkout connection in one
state update. Additional items are filtered to that currency and cadence, and
Offer details presents Stripe billing as source data. The server still resolves
internal catalog IDs and overwrites all browser-supplied Stripe references and
amounts before an Offer event is emitted.

Checkout resolves the current active connection from the Organisation Durable
Object, checks that it still maps to the frozen merchant account, and sends the
Stripe form request through Nango. The stable Stripe idempotency key is forwarded
with `nango-proxy-idempotency-key`; no backend Nango SDK or Stripe secret is
required.

| Gate                                       | Result  | Notes                                                                                        |
| ------------------------------------------ | ------- | -------------------------------------------------------------------------------------------- |
| Rust unit tests                            | Passed  | 56 tests across `cloud-core`, `workers-shared`, the cloud Worker, and Workflows.             |
| Rust wasm-target Clippy                    | Passed  | All four changed Rust packages pass with warnings denied.                                    |
| Rust formatting                            | Passed  | `cargo fmt --check` completed cleanly.                                                       |
| Cloud Worker build                         | Passed  | The Worker WASM was rebuilt locally.                                                         |
| Cloud Worker integration                   | Passed  | 14 tests, including signed Nango auth, catalog sync, and server-resolved Offer selections.   |
| Workflows build                            | Passed  | The Nango catalog and Checkout consumers build for Workers.                                  |
| Web typecheck                              | Passed  | Astro reports 0 errors and 5 non-blocking hints.                                             |
| Web lint and tests                         | Passed  | ESLint reports no errors; 6 focused files and 18 tests pass.                                 |
| Stripe sandbox duplicate-delivery exercise | Pending | Requires provisioned Nango and Stripe sandbox credentials; no remote provider call was made. |

No deployment, Nango mutation, Stripe request, or remote-resource command was
run.

## MVP step 5: Remove dead code and polish the demo

Status: Complete

### Direction

The retained product is the smallest end-to-end negotiation system: an owner
creates an Offer, a customer starts and resumes a Haggle, both sides negotiate in
realtime, an accepted agreement is sealed, and the merchant chooses either Lets
Haggle Checkout or its authenticated agreement API. Search, ingestion, retrieval,
evaluation, subscription billing, and tenant provisioning are outside that
boundary.

### Progress

- [x] Audit the reachable owner, customer, control-plane, and workflow paths.
- [x] Remove legacy dashboard routes and unconfigured analytics from the owner experience.
- [x] Reduce the widget worker and bundles to negotiation entry, resume, and Haggle transport.
- [x] Reduce Workflows to Checkout creation and customer or owner notifications.
- [x] Reduce the control-plane Worker and shared Rust contracts to Organisation, Offer, SessionRequest, and HaggleSession.
- [x] Remove unreachable deployables, packages, bindings, and dependencies from both workspaces.
- [x] Rename active packages and deployables after the reduced workspace returned green.
- [x] Add deterministic demo data and a one-command local start.
- [x] Run the repository test, type, lint, build, and source-audit passes.
- [x] Run the clean-browser, mobile, and deliberately visible recovery rehearsals.

### Implemented

- Removed the API, dispatcher, evaluation, MCP, and retrieval deployables plus the
  ask-stream, chunking, data-plane-auth, native event-sourcing, and pipeline-spec
  packages. Both workspace manifests now contain only the active negotiation
  runtime and the retained marketing reference.
- Kept `apps/marketing` unchanged as design and content reference material. It is
  documented as outside the Lets Haggle runtime and is not approved for deployment.
- Reduced the control plane to Organisation, Offer, SessionRequest, HaggleSession,
  merchant agreement, widget gateway, and realtime paths. Removed
  RAG aggregates, read models, queues, crons, migrations, bindings, and dependencies.
- Removed the unused owner-handle onboarding and SlugRegistry Durable Object. The
  Clerk organization is now the sole owner identity and selecting or creating it
  opens the negotiation desk directly.
- Reduced shared contracts and Worker utilities to negotiation, Clerk, Durable
  Object, CORS, D1, cache, and connected-account Checkout responsibilities. The
  auth runtime now registers only the Clerk claims extractor.
- Removed copied account IDs, routes, and resource IDs from active Wrangler files.
  Unprovisioned resources use explicit Lets Haggle placeholders and active configs
  contain no source deployment names.
- Renamed active Cargo crates and npm packages to Lets Haggle identities after the
  reduced Rust workspace passed.
- Added `npm run demo`, which serves a seeded Northline Studio merchant page and a
  deterministic in-memory negotiation. The path opens an offer, accepts a customer
  counter, returns a fixed owner proposal, seals a £9,600 agreement, and hands off
  to a local Stripe Checkout stand-in without contacting Stripe.
- Added an optional `recovery=notification` demo path. It shows the customer that
  the return email needs attention, permits negotiation to continue, and clears the
  notice when the customer counter receives the fixed owner response.
- Restricted email-field autofocus to desktop widths after the mobile browser pass
  showed that keyboard-oriented focus skipped the offer heading on first paint.
- Corrected owner Session commands and queries to route by `DoTarget` and made the
  string-valued batch-size binding explicit. These fixes restored owner reconnect,
  counter, acceptance, agreement, and inbox integration paths after the carve.

### Verification

| Gate                             | Result | Notes                                                                                                                                                   |
| -------------------------------- | ------ | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Rust workspace tests             | Passed | 143 tests: 105 across the active product plus 38 in the retained marketing worker.                                                                      |
| Rust wasm-target Clippy          | Passed | The complete seven-crate workspace passes with warnings denied.                                                                                         |
| Control-plane Worker integration | Passed | All 12 tests pass against rebuilt WASM, including offer lifecycle, two-party counters, reconnects, sealed agreement access, and owner inbox projection. |
| Auth Worker integration          | Passed | All 15 Clerk-configured integration tests pass against rebuilt WASM.                                                                                    |
| Web checks                       | Passed | Astro check reports 0 errors across 59 files; all 11 tests and the production build pass.                                                               |
| Widget checks                    | Passed | TypeScript reports no diagnostics; all 7 tests and all three browser bundles build.                                                                     |
| Active Rust Worker builds        | Passed | Control plane, Workflows, and Clerk auth complete Wrangler dry-run builds.                                                                              |
| Deterministic demo HTTP path     | Passed | Bootstrap, session entry, customer counter, fixed owner reply, exact acceptance, and ready Checkout handoff were exercised locally.                     |
| Active config and source audit   | Passed | No owner-slug routes, contracts, clients, modules, Durable Object bindings, or migrations remain.                                                       |
| Clean-browser and mobile pass    | Passed | Headless Chrome captures at 1440×1000 and 390×844 show the open offer without clipping, skipped content, or layout jumps.                               |
| Visible recovery rehearsal       | Passed | The optional delayed-email path enters attention, remains negotiable, and clears to accepted on the next proposal transition.                           |

No deployment or remote-resource command has been run. Active Wrangler configs
remain intentionally non-deployable until Lets Haggle KV, Turnstile, Clerk, domain,
and secret values replace the explicit placeholders.

## Follow-on: Offer installation

Status: Complete

The owner desk now links an active Offer's Review stage to its own installation
page. The page generates the exact floating-launcher script, supports every widget
corner, exposes the current public Offer ID separately, and keeps lifecycle and
exact-origin readiness visible beside the code. A multi-offer path emits one
shared loader, all active Offer IDs in one copy action, and an example
merchant-owned button using the public widget handle.

The standalone Northline demo now declares the loader once in its HTML instead of
injecting it on demand. Its three Offer ID placeholders are grouped at the top of
`public/config.js`, so preparing the deployed demo requires one compact edit and
does not duplicate the loader for each programme.

| Gate                    | Result | Notes                                                                                                                                              |
| ----------------------- | ------ | -------------------------------------------------------------------------------------------------------------------------------------------------- |
| Web typecheck           | Passed | Astro reports 0 errors and the existing 5 non-blocking hints.                                                                                      |
| Web lint                | Passed | ESLint reports no errors.                                                                                                                          |
| Web tests               | Passed | All 8 files and 26 tests pass, including generated loader, Offer ID manifest, CSP, and route coverage.                                             |
| Demo source checks      | Passed | Both standalone demo JavaScript files pass `node --check`.                                                                                         |
| Web and widget build    | Passed | `npm run demo` rebuilt the widget bundles, Rust Workers, and owner app before starting the seeded stack.                                           |
| Desktop and mobile pass | Passed | Headless Chrome at 1440×1200 and 390×844 shows the install spine, controls, code surface, and origin rail without clipping or horizontal overflow. |

No deployment or remote-resource command was run.

## Full local judge environment

Status: design complete, implementation pending

The existing `npm run demo` is a reliable customer-only rehearsal, but its
in-memory Session, automatic owner reply, floating launcher, and static Checkout
stand-in do not demonstrate the owner product or production transport. The
replacement is specified in `docs/LOCAL_DEMO_PLAN.md`.

The approved direction keeps the real Astro owner desk, control plane,
event-sourced Durable Objects, role-safe projections, WebSockets, effects, and
queues. A local composition replaces only Clerk, Turnstile, Nango, Stripe, and
email at their external boundaries. It adds a Northline Studio pricing page with
an inline `Haggle with me` action, a manual two-party judge path, a command-driven
seed, a local inbox, a Checkout request mirror, and separate first-run and
recovery scenarios.

No code, schema, migration, deployment, or remote-resource change is recorded for
this slice yet.
