# Build week day 2: Stripe App integration

## Outcome

An owner installs the Lets Haggle Stripe App into an existing Stripe account,
imports that account's Products and Prices, configures an Offer from the imported
catalog, and creates Stripe-hosted Checkout from the exact frozen agreement.

Lets Haggle uses Stripe App OAuth 2.0 through Nango. It does not onboard connected
accounts, manage money movement, consume payment webhooks, or represent payment
state.

## Decisions

- Use Nango's channel-aware Stripe App provider for pre-publication External Test
  links and the regular `stripe-app` provider after publication.
- Supply the Stripe App Domain through backend Connect Session configuration,
  never through merchant input.
- Supply a connection-specific Nango `webhook_url` from trusted Worker
  configuration so a shared Nango environment does not route Lets Haggle
  authorization events through another product.
- Persist the Nango provider-config key selected for each connection so catalog
  synchronization, reconnect, and Checkout survive a later provider switch.
- Keep one stable internal Stripe connection ID per organisation and environment.
- Store Nango connection IDs and verified Stripe account IDs as separate external
  identifiers.
- Let Nango hold and refresh merchant OAuth credentials. No aggregate stores an
  OAuth access or refresh token.
- Read Products and Prices through the Nango proxy into an Organisation-owned
  catalog snapshot.
- Create Checkout through the Nango proxy with the merchant OAuth token injected
  by Nango.
- Preserve the Session-owned frozen agreement, Checkout ledger, and stable Stripe
  idempotency key.
- Keep payment, invoice, subscription, refund, dispute, receipt, and fulfilment
  webhooks in the merchant's system.
- Retain only Nango's signed authorization lifecycle callback. Product and Price
  freshness comes from explicit synchronization rather than Stripe webhooks.

## Stripe App permissions

Start with the smallest permission set that supports the product:

- `account_read`
- `product_read`
- `plan_read`
- `checkout_session_read`
- `checkout_session_write`

Verify both one-time and subscription Checkout in a Stripe sandbox before adding
any permission. Do not request Charge, Customer, PaymentIntent write, webhook,
refund, dispute, or subscription-management permissions unless a sandbox failure
proves that Checkout itself requires one.

## Architecture

```text
Owner desk
  -> authenticated Nango Connect Session proxy
  -> Stripe App OAuth install
  -> signed Nango authorization callback
  -> Organisation StripeConnection aggregate
  -> persisted catalog synchronization effect
  -> Workflows Nango proxy client
  -> Stripe Account, Product, and Price APIs
  -> resolved Organisation command
  -> StripeCatalog snapshot and owner selector

Accepted agreement
  -> Session commerce job with frozen commercial terms
  -> resolve the current Nango binding for the frozen internal connection
  -> verify the Stripe account still matches the agreement
  -> Nango proxy creates Checkout with the stable idempotency key
  -> Session records Checkout ready or attention
```

## Domain model

### StripeConnection

The Organisation Durable Object owns the connection aggregate.

```text
stripe_connection_id
organisation_id
environment: sandbox | live
state: pending | active | auth_error | disconnected
provider_config_key
nango_connection_id
stripe_account_id
display_name
last_error_code
```

Commands:

- `InitiateStripeConnection`
- `ActivateStripeConnection`
- `FailStripeConnection`
- `DisconnectStripeConnection`

The internal ID is deterministic for organisation plus environment. Reconnecting
can replace the Nango connection ID only when the verified Stripe account remains
the same. Moving to another Stripe account requires an explicit disconnect and
new connection lifecycle.

### StripeCatalog

The Organisation Durable Object owns a bounded snapshot for each Stripe
connection.

```text
stripe_connection_id
stripe_account_id
environment
status: never_synced | syncing | ready | attention
current_sync_id
products
prices
last_synced_at
last_error_code
```

Commands:

- `RequestStripeCatalogSync`
- `RecordStripeCatalogSyncSucceeded`
- `RecordStripeCatalogSyncFailed`

Products and Prices become visible atomically after a complete paginated fetch.
An older synchronization result cannot replace a newer request. Missing or
archived objects remain identifiable so affected Offers can enter attention
without rewriting frozen sessions or agreements.

## Owner experience

Home is the organisation's stable entry point. Creating or selecting a Clerk
organisation returns there. Until the organisation has imported one active fixed
one-time, monthly, or yearly Price, Home opens a non-dismissable required-action
dialog that owns:

- sandbox or live catalog choice
- Stripe App authorization and reconnect
- verified account progress
- automatic initial Product and Price import
- safe retry after a closed popup, authorization problem, or import problem
- the `Account -> Catalog -> First offer` handoff

The same product screens and domain path are used for demonstrations and
production. The secretless local judge environment replaces Clerk, Turnstile,
Nango, Stripe, and email only at their external boundaries. It does not add a
browser-enabled auth bypass or a second seeded owner UI. The complete local
composition is defined in `docs/LOCAL_DEMO_PLAN.md`.

Completion is historical. Once an organisation has imported a usable catalog,
later disconnects or authorization problems do not lock the owner out of existing
Offers or Haggles. Home shows an attention notice and creation remains protected
by current connection readiness.

Organisation-wide Stripe Settings remains the maintenance surface for:

- Connect Stripe
- reconnect when authorization needs attention
- connected account name without exposing raw provider IDs
- sandbox or live badge
- Refresh Stripe catalog
- disconnect with explicit confirmation
- last synchronized time
- safe synchronization error and retry state

The Offer workbench removes free-text Stripe account, Product, and Price IDs and
automatically binds the active usable connection. Owners only select imported
catalog items. Browser commands carry internal connection and catalog item IDs;
the Organisation resolves verified Stripe references into the Offer snapshot.
New Offers begin with Product rather than generic billing configuration. The first
eligible Price derives the Offer name when blank, currency, cadence, item amount,
price bounds, and Checkout connection in one update. Offer details confirms those
Stripe-owned values, while later package items are restricted to the established
currency and cadence.

## Catalog synchronization

An initial synchronization starts after account activation. Owners can request
another synchronization at any time. Duplicate requests are coalesced while one
is active.

Workflows retrieves every page of:

- `GET /v1/account`
- `GET /v1/products`
- `GET /v1/prices`

The result is normalized and sent back as one resolved command. A failed fetch
does not partially replace the previous ready snapshot. Scheduled refresh can be
added later without changing the domain commands.

## Checkout transport

Refactor the focused Stripe client from platform-key connected-account requests
to Nango-proxied merchant requests:

- remove the platform Stripe secret and `Stripe-Account` header
- resolve the current Nango connection from the frozen internal Stripe connection
- send the existing form-encoded Checkout body through Nango
- forward the existing Stripe `Idempotency-Key`
- keep inline `price_data` tied to imported merchant Product IDs
- keep only opaque agreement identity, version, and terms hash in metadata

Before the refactor is accepted, a sandbox test must prove that Nango preserves
form encoding and Stripe idempotency headers.

## Implementation order

### Slice 1: connection foundation

- Add shared Stripe connection commands, queries, environment, state, and ID
  derivation.
- Add the Organisation aggregate, command processor, event decoding, projector,
  repository, authorization, and query path.
- Cover replay, reconnect, account mismatch, duplicate callback, and disconnect.

Exit when the Organisation can durably create, activate, fail, list, and
disconnect sandbox and live Stripe connection records.

### Slice 2: Nango authorization

- Port the SearchCrucible connect-session, reconnect, and signed webhook routes.
- Port the frontend Nango wrapper and popup failure handling.
- Add the Home required-action dialog and the owner Stripe Settings card.
- Route incomplete organisations to Home without applying the gate to API or
  Nango callback traffic.
- Release the first-run gate after the first import containing an eligible fixed
  Price and do not re-lock returning owners after later connection trouble.
- Verify the installed account through `GET /v1/account` before activation.

Exit when an owner can install and reconnect the sandbox Stripe App without any
OAuth credential entering the browser, event stream, or logs.

### Slice 3: catalog synchronization

- Add catalog contracts, aggregate, projector, and read model.
- Add the persisted synchronization effect and commerce queue job.
- Adapt the SearchCrucible Nango proxy client for paginated Stripe reads.
- Add automatic initial sync and explicit owner refresh.

Exit when repeated refreshes produce one current atomic Product and Price
snapshot and surface archived references safely.

### Slice 4: Offer catalog selector

- Replace manual Stripe identifiers with connection and catalog selection.
- Start a new Offer with Product and Price, then derive identity, currency,
  cadence, immutable amount, and connection atomically.
- Resolve browser selections into server-owned Offer snapshots.
- Enforce account, environment, currency, recurring interval, and active-object
  consistency on update and activation.

Exit when a browser cannot author an external Stripe account, Product, Price, or
Checkout amount.

### Slice 5: Checkout through Nango

- Adapt the Stripe client to the Nango proxy transport.
- Resolve the current Nango binding while preserving the frozen Stripe account.
- Preserve the Session Checkout ledger and stable idempotency key.
- Classify Nango and Stripe failures as retryable or terminal.

Exit when duplicate commerce jobs create one logical sandbox Checkout in the
merchant account for both one-time and subscription agreements.

### Slice 6: release verification

- Exercise connect, sync, Offer activation, negotiation, acceptance, Checkout,
  reconnect, catalog drift, and merchant handoff.
- Prove success and cancel navigation never create payment state.
- Update `MVP_PLAN.md`, `BUILD_WEEK_PROGRESS.md`, `STRIPE_INTEGRATION.md`,
  `EVENT_SOURCING_FLOWS.md`, `MANUAL_SETUP.md`, and UI documentation.

## Day 2 completion checklist

- [x] Stripe connection contracts and deterministic IDs
- [x] Organisation StripeConnection aggregate and tests
- [x] Organisation projector, repository, command, and query wiring
- [x] Nango authorization routes and signature verification
- [x] Home, first-run Stripe dialog, and Settings connection controls
- [x] Initial and manual catalog synchronization
- [x] Imported Product and Price selector
- [x] Product-first Offer creation with Stripe-derived details
- [x] Nango-proxied Checkout
- [ ] Sandbox idempotency exercise
- [x] Progress and architecture documentation reconciled

## Non-goals

- Stripe Connect or Express account onboarding
- application fees or Lets Haggle transaction revenue
- payment status or payment history
- Checkout completion, invoice, subscription, refund, or dispute webhooks
- merchant fulfilment, receipts, tax registration, or order lifecycle
- modifying merchant Products or Prices
- creating a permanent Price for each negotiated agreement
