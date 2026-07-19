# SearchCrucible copy-and-carve plan

> Historical migration record. The repository shape and initial surfaces below
> describe the copy-and-carve starting point. Current product and Stripe decisions
> live in `MVP_PLAN.md`, `UI_SCREEN_PLAN.md`, and `STRIPE_INTEGRATION.md`.

## Rule of the migration

Copy first, prove the copied baseline, then carve. Do not re-create tested
infrastructure from memory and do not combine the copy with a repository-wide
rename.

The source repository stays untouched. Lets Haggle becomes a separate repository
with its own history after generated files, installed dependencies, secrets, and
SearchCrucible Git metadata are excluded.

## Initial repository shape

Copy the whole SearchCrucible source tree, subject to the exclusions below. This
keeps every Cargo workspace member and npm workspace present, so the first baseline
is meaningful and `cargo metadata` does not begin broken. The planned survivors
after the first successful carve are:

```text
Cargo.toml
Cargo.lock
package.json
package-lock.json
rust-toolchain.toml
rustfmt.toml
scripts/
apps/cloud/web/
apps/cloud/worker/
apps/cloud/widget/
apps/cloud/workflows/
services/auth-service/
packages/cloud-core/
packages/event-sourcing-rs/
packages/workers-shared/
```

All other source packages remain temporarily even when they look unrelated. Delete
them only after `cargo metadata`, npm workspace resolution, typecheck, and the
selected tests prove their consumers are gone. This is intentionally copy then
clean, not copy a hand-picked subset and repair the manifests before anything can
run.

Never copy:

- `.git/`
- `.wrangler/`, `.astro/`, `target/`, `dist/`, and generated `build/`
- any `node_modules/`
- `.dev.vars`, local environment files, certificates, or secrets
- production data, R2 artifacts, or tenant bundles
- `services/mail-service/`

Create a new root `AGENTS.md` as part of the first cleanup. It should describe Lets
Haggle, not preserve SearchCrucible instructions that no longer fit.

## Reuse map

### `apps/cloud/web`

Keep initially:

- Astro Cloudflare SSR configuration
- Clerk integration and middleware ordering
- custom `<Island>` loader and lifecycle cleanup
- authenticated organization and workspace routing foundations
- `src/lib/api` context injection and BACKEND service binding facade
- TanStack Query keys, descriptors, provider, and realtime runtime
- hibernatable WebSocket client and reconnect behavior
- feedback components and non-blanking error states
- route centralization
- layouts, theme switch, security headers, and CSP duplication discipline
- Stripe proxy route patterns

Carve or replace:

- pipeline, corpus, connector, traffic, trace, evaluation, widget, REST, and MCP
  product screens
- RAG-specific API descriptors and query keys
- PostHog events that name SearchCrucible concepts
- marketing and docs content that does not serve the hackathon demo

New surface:

```text
/offers
/offers/new
/offers/[offer_id]
/offers/[offer_id]/install
/haggles
/haggles/[session_id]
/catalog
/settings/stripe
/settings/notifications
/h/[session_id]
```

Use existing static Astro pages for shells and one purpose-built read model per
interactive island. The live offer editor, install preview, session inbox,
negotiation room, Stripe setup, and catalog each own one interaction lifetime.
See [UI_SCREEN_PLAN.md](UI_SCREEN_PLAN.md).

### `apps/cloud/worker`

Keep initially:

- `event-sourcing-rs` repository, snapshots, event store, and cache
- physical CQRS directory layout
- Organisation and Workspace DO fetch, alarm, schema, projector, process-manager,
  effect-ledger, and hibernatable WebSocket machinery
- ingress authentication, CORS, service-binding auth, and websocket middleware
- Stripe webhook signature verification
- command and query envelopes
- structured setup and config patterns
- unit and integration test harnesses

Transform:

- Organisation DO becomes the owner-account boundary with Stripe connection,
  catalog, offer, and SessionRequest aggregates, their projections, and the owner
  inbox.
- A narrow copy of the Workspace DO runtime becomes
  `HaggleSessionDurableObject`, keyed by `session_id`.
- Do not retain the copied owner-slug registry. A later Stripe route registry may
  reuse its plain-SQL pattern without keeping a separate owner-handle lifecycle.
- Widget-config domain code is the nearest starting point for the offer aggregate,
  allowed origins, validation, and creator-controlled active state inside
  the Organisation DO.
- The Organisation WebSocket change-set publishes offer and inbox snapshots. The
  Session DO publishes the live negotiation snapshot.
- Process-manager effects become Session DO initialization, customer resume email,
  owner notification, Stripe onboarding and catalog sync, Checkout, owner-inbox
  summary, and authenticated agreement handoff support.

Remove after the new slices work:

- ingestion, documents, connectors, pipelines, evaluations, traces, traffic,
  metering, quotas, provisioning, tenant dispatch, R2, Analytics Engine, and RAG
  crons
- Workers-for-Platforms bindings and tenant lifecycle
- SearchCrucible plan and credit logic

Follow the copied [style guide](../architecture/STYLE_GUIDE.md). Do not collapse the
layers merely because the project is time-boxed.

### `apps/cloud/widget`

Keep initially:

- esbuild split-bundle pipeline and stable loader name
- loader boot, lazy app loading, fixed product styling, and public API handle
- exact origin normalization and fail-closed tests
- lazy Turnstile loader, single-use token behavior, token-size cap, and Siteverify
  validation
- CORS behavior and CSP documentation pattern
- local mock harness and Vitest configuration

Transform:

- replace publishable SearchCrucible key with `offer_id`
- replace `GET /v1/widget/config` with a DO-local projected query routed from the
  self-routing `offer_id`; bind its grant to a config version and recheck aggregate
  state in `RequestHaggleSession`
- replace `POST /v1/query` with active session creation
- replace corner Ask panel with centered haggle dialog
- replace answer-stream UI with email entry, offer table, proposals, and resume state
- preserve first-interaction Turnstile execution

An iframe is the preferred final isolation boundary. If integrating it threatens
the end-to-end result, keep the copied Shadow DOM for the hackathon and isolate the
participant token in module closure. Record iframe conversion as the first
post-hackathon security change. Do not attempt both halfway.

### `apps/cloud/workflows`

Keep:

- queue consumer setup
- retryable versus terminal failure classification
- typed job dispatch
- Durable Object callback clients
- test configuration

Replace consumers with:

- Stripe onboarding preparation
- customer resume email
- owner session and turn email
- Stripe catalog synchronization
- Stripe Checkout preparation

Use separate message variants and stable idempotency keys even if they share one
queue for the hackathon. Consumers report each resolved outcome with a DO command;
they do not produce the next queue job directly.

### `services/auth-service`

Reuse as-is at first. It remains the stateless Clerk token verifier. Rename only
after the owner dashboard and API authenticate successfully in the copied project.

### `packages/cloud-core`

Keep the serde wire-envelope conventions and routing helpers. Add Organisation,
StripeConnection, StripeCatalog, Offer, SessionRequest, and HaggleSession commands
and queries beside the copied contracts first. Add typed notification, commerce,
and fulfillment jobs plus every integration-result command. Delete RAG variants
only after frontend and Worker compile errors have guided every consumer removal.

Wire variant names remain breaking contracts between the browser and Worker, even
during the hackathon.

### `packages/event-sourcing-rs`

Reuse unchanged. This is tested infrastructure and not part of the product
experiment.

### `packages/workers-shared`

Keep:

- Clerk auth client and `User` model
- Durable Object CQRS client patterns
- CORS and request helpers
- generic Worker HTTP client
- Stripe Basic-auth and form POST machinery
- Stripe idempotent-customer and Checkout patterns

Extend the Stripe client rather than adding a second client:

- optional `Stripe-Account` header
- connected Product and Price list/retrieve
- inline `price_data` Checkout items
- Connect account status and deauthorization
- Connect webhook object retrieval

Remove R2, AI, Analytics Engine, and storage utilities only after their consumers
are gone.

## Baseline command set

Record the actual commands and results in the new repository. The intended initial
check set is:

```sh
npm ci
npm run typecheck --workspace=web
npm run test --workspace=search-crucible-widget
npm run test:unit --workspace=search-crucible-cloud-worker
npm run test --workspace=search-crucible-auth-service
npm run build --workspace=search-crucible-widget
```

Names may differ in the copied package manifests. Use the copied scripts rather
than inventing replacements. Avoid running the full root build until removed
deployables are either retained or cleanly removed from both workspace manifests.

After every carve step, run the narrowest affected test plus:

- cloud web typecheck
- widget typecheck and tests
- Rust unit tests for the changed control-plane crate
- formatting for changed files

## Dependency deletion order

Delete from the leaves inward:

1. unused dashboard pages and components
2. matching frontend descriptors, query keys, and contracts
3. matching ingress routes
4. matching read models and websocket dependencies
5. matching command processors and aggregates
6. matching effects and queue messages
7. bindings and configuration
8. shared package dependencies
9. unused workspace packages and root manifest entries

This order lets compiler errors identify real consumers. Deleting shared packages
first creates noisy failures and wastes hackathon time.

## Rename order

Delay broad renames until the first Offer and Session commands work end to end.
Then rename in this order:

1. customer-visible copy, titles, routes, and theme
2. environment variables and deploy names used by the demo
3. package names and npm workspaces
4. Rust crate names and Cargo workspace entries
5. internal SearchCrucible prefixes in retained contracts

Keep renames mechanical and separate from domain changes where possible. A clean
diff is useful even in a hackathon because it makes regressions faster to locate.

## Demo seed

Provide one deterministic connected Stripe test merchant and one offer:

- AI Starter base product
- Priority support optional product
- Advanced analytics optional product
- five included seats with a bounded quantity range
- a visible monthly baseline
- a customer-negotiable support price
- one exact local or preview allowed origin

The seed should create the same IDs or expose them from one setup command. The
owner dashboard still edits real Durable Object state; the seed merely avoids
manual setup before every judge run.

## Definition of carved, not rewritten

The reuse strategy succeeded if the finished project still uses the copied:

- Clerk verification boundary
- Astro island and realtime runtime
- event store, projectors, alarms, and effect ledger
- hibernatable WebSocket protocol
- widget Turnstile and origin gate
- queue retry classification
- Stripe request and webhook foundations

The judge should not see SearchCrucible, but the implementation should retain its
tested bones.
