# Stripe integration

## Decision

Lets Haggle installs a Stripe App into a merchant's existing Stripe account with
OAuth 2.0. Nango provides the authorization UI, stores and refreshes the OAuth
credentials, and proxies authenticated Stripe API requests.

This is not a Stripe Connect onboarding flow. Lets Haggle does not create connected
accounts, embed payment infrastructure, move money between accounts, or take an
application fee. Stripe Connect and Express remain outside the first release.

Use Nango's channel-aware Stripe App provider for Stripe External Test links. The
control plane supplies the link's `chnlink_...` App Domain and Lets Haggle's
public Nango callback as headless connection configuration when it creates the
Connect Session. The connection-specific `webhook_url` bypasses the shared Nango
environment webhook destinations, allowing the environment to be shared with
other products safely. Live External Test currently uses the
`stripe-app-sandbox-external-live` integration ID with live credentials. After
Stripe publishes the app, new live connections can switch to `stripe-app`
without an App Domain.

Stripe's OAuth redirect URI is Nango's callback. The browser receives only a
short-lived Nango Connect Session token and never receives a Stripe or Nango
secret. The Nango provider-config key used to authorize each account is persisted
with that connection so reconnect, catalog synchronization, and Checkout continue
to use the same credentials after the default live integration changes.

References:

- [Nango Stripe App integration](https://nango.dev/docs/integrations/all/stripe-app)
- [Stripe App OAuth](https://docs.stripe.com/stripe-apps/api-authentication/oauth)
- [Stripe App permissions](https://docs.stripe.com/stripe-apps/reference/permissions)

## Responsibility boundary

Lets Haggle ends at one of two states:

1. a Stripe-hosted Checkout Session is ready for the exact accepted agreement; or
2. the immutable agreement is available to the merchant's own payment flow.

The merchant owns payment webhooks, payment state, receipts, fulfilment, refunds,
disputes, tax configuration, and subscription lifecycle. Lets Haggle has no
`paid` state and does not consume Checkout completion, PaymentIntent, invoice,
subscription, refund, or dispute events.

Success and cancel URLs are navigation only. Returning from Stripe cannot prove
payment or change the accepted agreement.

## Stripe App permissions

Start with the smallest permission set that supports account verification,
catalog reads, and Checkout creation:

- `account_read`
- `product_read`
- `plan_read`
- `checkout_session_read`
- `checkout_session_write`

The exact manifest must be verified in a Stripe sandbox. Do not add Customer,
Charge, PaymentIntent, subscription-management, refund, dispute, or webhook write
permissions unless Checkout creation fails without a documented permission.

## Connection lifecycle

The Organisation Durable Object owns one deterministic `StripeConnection`
aggregate per organisation and environment.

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

The owner desk requests a Nango Connect Session from the control plane and opens
Nango's authorization window. Nango sends a signed authorization lifecycle
callback to:

```text
POST /api/v1/stripe/nango/webhook
```

The control plane verifies `X-Nango-Hmac-Sha256` over the raw body, checks the
organisation, environment, provider, and deterministic connection tags, then
calls `GET /v1/account` through Nango. The connection becomes active only after
that response supplies a valid Stripe account ID.

Reauthorization may replace the Nango connection ID but cannot switch an existing
internal connection to another Stripe account. A different account requires an
explicit disconnect and new connection lifecycle. Duplicate successful callbacks
are idempotent and do not start redundant catalog synchronizations.

OAuth access and refresh tokens never enter browser state, commands, events,
projections, queue jobs, or application logs.

## Catalog synchronization

Authorization starts the first Product and Price synchronization. An owner can
request another synchronization from Stripe Settings at any time. Requests are
coalesced while a synchronization is active.

The Workflows Worker uses the Nango proxy to retrieve every bounded page of:

- `GET /v1/account`
- `GET /v1/products?limit=100`
- `GET /v1/prices?limit=100`

The account is verified again before data is accepted. Products and Prices are
normalized into a maximum of 1,000 objects of each type and returned in one
internal result command. The Organisation publishes the new snapshot atomically.
A failed synchronization leaves the previous complete snapshot intact.

Each imported Product and Price receives a deterministic, connection-scoped
internal UUID. Owner queries expose those internal IDs and safe display fields,
not the external Stripe IDs used to execute Checkout.

Lets Haggle does not subscribe to Product or Price webhooks. The merchant changes
its catalog in Stripe and deliberately presses `Refresh catalog` when Lets Haggle
should import the new state. A scheduled refresh can be added later without
changing the aggregate contract.

## Offer selection and snapshots

Stripe authorization is organisation setup, not Offer setup:

1. first run opens the required Stripe setup dialog on Home;
2. Stripe Settings owns connect, reconnect, refresh, and disconnect;
3. a new Offer automatically binds the active usable internal connection;
4. Product initially lists every imported active positive fixed one-time,
   monthly, or yearly Price without constraining the choice to a placeholder
   currency or cadence;
5. choosing the first Price derives the Offer name when blank, currency, billing
   cadence, Product snapshot, immutable amount, price bounds, and connection in
   one update;
6. additional Products list only Prices matching the established currency and
   cadence, while Offer details presents Stripe billing fields as source data;
7. the Organisation resolves the internal connection and catalog Price IDs before
   the Offer command reaches the aggregate.

The browser cannot author the Stripe account, Product, Price, or imported list
amount. Browser-supplied external values are ignored and replaced from the current
Organisation-owned snapshot. Resolution also rejects:

- a catalog item from another connection;
- an inactive Product or Price;
- a custom Price without a fixed positive amount;
- a currency mismatch;
- a one-time versus recurring mismatch;
- a recurring interval other than one matching month or year.

The resolved Offer event stores the verified account and Product references needed
to freeze a future Session. Later catalog refreshes never rewrite an existing
Offer event, Session, proposal, or agreement.

Merchant-managed offers keep their owner-authored commercial items and clear all
Stripe connection and catalog references.

## Turning an agreement into Checkout

Checkout is built only from the frozen Session agreement and its persisted
Checkout attempt. The job contains:

```text
organisation and session identity
agreement identity, version, and terms hash
internal Stripe connection ID
verified Stripe account ID frozen by the Offer
billing mode, interval, and currency
imported Product reference per line
agreed quantity and integer minor-unit amount per line
merchant success and cancel URLs
attempt and stable idempotency key
```

Before making the POST, Workflows resolves the current connection through an
internal-only Organisation query. It requires an active connection and verifies
that its Stripe account still equals the frozen account. It then sends the existing
form-encoded Checkout body through:

```text
POST https://api.nango.dev/proxy/v1/checkout/sessions
Provider-Config-Key: {connection.provider_config_key}
Connection-Id: {nango_connection_id}
Content-Type: application/x-www-form-urlencoded
nango-proxy-content-type: application/x-www-form-urlencoded
nango-proxy-idempotency-key: {stable_checkout_key}
```

The unprefixed content type tells Nango how to read the request. Nango replaces
its own Authorization header with the merchant OAuth credential and forwards the
prefixed content type and idempotency headers to Stripe. There is no platform
Stripe secret and no `Stripe-Account` header.

The Checkout form uses inline `price_data`:

```text
mode: payment | subscription
line_items[n].price_data.product: resolved imported Product ID
line_items[n].price_data.currency: accepted agreement currency
line_items[n].price_data.unit_amount: accepted integer minor amount
line_items[n].price_data.recurring.interval: accepted cadence, when recurring
line_items[n].quantity: accepted quantity
metadata.haggle_agreement_id: opaque agreement ID
metadata.haggle_agreement_version: immutable agreement version
metadata.haggle_terms_hash: canonical agreement hash
metadata.haggle_session_id: opaque session ID
```

References:

- [Nango proxy POST requests](https://nango.dev/docs/reference/backend/http-api/proxy/post)
- [Stripe Checkout Sessions](https://docs.stripe.com/api/checkout/sessions/create)
- [Stripe idempotent requests](https://docs.stripe.com/api/idempotent_requests)

## Idempotency and failure handling

The Session persists the Checkout attempt and idempotency key before publishing
the commerce job. Duplicate queue deliveries reuse the identical form body and
key. Stripe therefore returns one logical Checkout Session for one agreement
attempt, while the Session ledger remains authoritative if Stripe later prunes
its idempotency record.

Retryable failures:

- network and proxy transport failures;
- rate limiting;
- Nango or Stripe server errors;
- Organisation resolution failures caused by transient service errors.

Merchant-attention failures:

- missing, inactive, or mismatched Stripe connection;
- expired or revoked authorization;
- invalid Checkout configuration;
- rejected Product, currency, cadence, or amount;
- a successful response without a Checkout URL.

The returned hosted Checkout URL is a different contract from the merchant's
success and cancel URLs. It may contain Stripe's opaque fragment or use a Stripe
custom domain, so the control plane accepts a whitespace-free HTTPS URL up to
2,048 characters rather than applying the 500-character merchant return-URL
limit.

An attention result never changes the agreement. It records a safe reason code
and leaves payment resolution with the merchant. Replaying the same frozen job
after correcting the integration may move that same attempt from attention to
ready, but it cannot change the agreement, account, attempt, or idempotency key.
A late attention result cannot replace an already ready Checkout handoff.

## Authenticated agreement handoff

Both Checkout modes produce the same immutable agreement resource:

```text
GET /api/v1/agreements/{agreement_id}
Authorization: Bearer {merchant_integration_key}
```

The credential is scoped to one organisation. Unknown agreements, wrong
credentials, and cross-organisation access share the same not-found response.
The resource contains the accepted commercial manifest and omits negotiation
limits, participant credentials, decrypted contact details, and mutable Offer
state.

For Stripe-hosted Checkout, opaque agreement identity in Stripe metadata lets the
merchant retrieve this resource from its own payment webhook handler. For
merchant-managed mode, the merchant uses the resource to build its own payment or
order flow.

## First-release restrictions

- one currency per Offer and Session;
- one recurring interval per subscription basket;
- one-time or flat monthly/yearly recurring Prices;
- no mixed recurring and one-time basket;
- no physical goods or shipping;
- no subscription modifications or prorations;
- no coupons or promotion-code stacking;
- no customer-supplied Product or Price IDs;
- no zero, negative, tiered, metered, or custom-unit Prices;
- no application fee or Lets Haggle transaction revenue;
- no creation or editing of merchant Products and Prices.

## Release gate

Code-level tests cover deterministic identities, callback signatures, account
mismatch, atomic catalog replacement, browser-forgery replacement, frozen
Checkout construction, Nango form encoding, forwarded idempotency header naming,
and repeated command behavior.

Release still requires a credentialed Stripe sandbox exercise proving:

- the Stripe App permissions allow account, Product, Price, and Checkout calls;
- Nango forwards the form body and Stripe idempotency header unchanged;
- one-time and monthly or yearly Checkout both open on the installed merchant
  account;
- repeating one queue job returns one logical Checkout Session;
- success and cancel navigation do not create payment state in Lets Haggle.
