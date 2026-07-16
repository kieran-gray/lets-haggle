# Stripe integration

## Recommendation

Use Stripe Connect with Standard connected accounts and create direct charges on
the offer owner's account. Lets Haggle should be a software platform, not the
merchant of record.

For a direct charge, the payment object belongs to the connected account, the
connected merchant's branding appears in Checkout, and the connected merchant is
responsible for refunds and chargebacks. Stripe documents direct charges as a fit
for SaaS platforms and supports creating Checkout Sessions for the connected
account with the `Stripe-Account` header. See
[Stripe's direct charge guide](https://docs.stripe.com/connect/direct-charges)
and [Connect account types](https://docs.stripe.com/connect/accounts).

This choice needs legal and commercial confirmation before implementation. The
charge type determines merchant-of-record presentation, payment liability, data
visibility, refunds, disputes, and fees.

## Connection lifecycle

1. The authenticated owner starts Stripe Connect onboarding from the dashboard.
2. `RequestStripeOnboarding` emits `StripeOnboardingRequested`; the Organisation
   process manager queues the external Stripe operation.
3. The Workflows Worker creates or links the connected account and Account Link
   using server-side Stripe credentials, then reports a resolved result command.
4. The Organisation DO records only the Stripe connected account ID, mode, status,
   and capabilities. Offer aggregates in that same DO reference the account and
   the relevant catalog snapshot. No aggregate stores a merchant secret key.
5. A process-manager effect strongly registers connected account ID to Organisation
   DO routing in the Stripe route registry.
6. Connect webhooks keep `charges_enabled`, connection, and requirements state
   current.
7. Offers cannot become active until the account can create the required payment
   or subscription mode.
8. `account.application.deauthorized` or a disabled account suspends new sessions
   and marks active sessions as needing owner attention before Checkout.

Account Links are short-lived bearer URLs. Store only ciphertext and expiry in the
event stream and decrypt them in the authenticated redirect route. The full flow is
defined in [EVENT_SOURCING_FLOWS.md](EVENT_SOURCING_FLOWS.md).

Test and live data are separate. A live `offer_id` must never resolve a test-mode
connected account or catalog object.

## Catalog model

Stripe Product and Price objects are useful inputs, but they are not the complete
Lets Haggle domain.

An owner imports selected active Products and Prices from the connected account.
Lets Haggle stores stable internal item IDs plus a catalog snapshot:

- Stripe connected account ID
- Product ID and display snapshot
- baseline Price ID
- currency, tax behavior, recurring interval, and amount
- negotiation policy
- entitlement or provisioning mapping
- last synchronized Stripe object version or timestamp

Stripe Price amounts cannot be edited after creation. Stripe recommends creating a
new Price and archiving the old one. That makes a synchronized snapshot and drift
handling essential. See [Manage products and prices](https://docs.stripe.com/products-prices/manage-prices).

Connect webhooks for connected-account activity mark the Organisation DO's catalog
aggregate dirty. Its process-manager effect retrieves a current bounded catalog
snapshot and reports it with a result command. Offer and live-session snapshots are
never mutated by the refresh. Webhooks are not ordered, so the integration
retrieves current objects when order matters.

## Turning an agreement into Checkout

Stripe Checkout accepts inline `price_data`, including for a mixed subscription
cart. This means Lets Haggle can create line items from an external, negotiated
agreement without creating a permanent Price for every counteroffer. Stripe
documents both stored Price IDs and inline `price_data` in
[How Checkout works](https://docs.stripe.com/payments/checkout/how-checkout-works).

The integration Worker builds the request only from the frozen agreement:

```text
connected account: agreement.stripe_connected_account_id
mode: payment or subscription
line_items[n].price_data.product: imported Stripe Product ID
line_items[n].price_data.currency: agreement currency
line_items[n].price_data.unit_amount: agreed integer minor amount
line_items[n].price_data.recurring: agreed cadence, when recurring
line_items[n].quantity: agreed quantity
customer_email: omitted in the MVP; Stripe Checkout collects the payer email
metadata.haggle_session_id: opaque session ID
metadata.agreement_version: immutable agreement version
metadata.terms_hash: canonical agreement hash
success_url and cancel_url: allowlisted merchant-configured HTTPS routes
```

The browser never submits a Stripe amount, Product ID, connected account ID,
application fee, success URL, cancel URL, or metadata value. Stripe metadata carries
only the opaque agreement ID, agreement version, and terms hash needed by the
merchant to retrieve the accepted manifest.

## Idempotency

Use a stable Stripe idempotency key for one agreement attempt:

```text
checkout:{environment}:{connected_account_id}:{session_id}:{agreement_version}:{attempt}
```

Persist the attempt before making the POST. A retry must use identical parameters.
Stripe accepts idempotency keys on POST requests and returns the first saved result
for a repeated key. Keys may be removed after at least 24 hours, so the Session DO's
own checkout ledger is still required. See
[Stripe idempotent requests](https://docs.stripe.com/api/idempotent_requests).

Only one non-expired Checkout Session may be current for an agreement. Multiple
button presses return that URL. Regeneration uses a new `attempt` only after the
prior Checkout Session is confirmed expired or unusable.

## Payment ownership boundary

The success redirect is not payment proof. Lets Haggle does not consume payment,
invoice, refund, dispute, or subscription webhooks and does not expose a `paid`
session state. Creating Checkout and returning from it records only that the exact
agreement was made available to the merchant-owned payment flow.

The connected merchant handles its own Stripe event destinations, fulfilment,
refunds, disputes, and subscription lifecycle. Lets Haggle retains a minimal
Connect webhook endpoint for integration maintenance only:

- `account.updated`
- `account.application.deauthorized`
- Product and Price changes used to mark the connected catalog dirty

Those events route by connected account ID through the strong Stripe route
registry. Verify their raw-body signatures, deduplicate provider event IDs, and
retrieve current Stripe state when ordering matters. See
[Connect webhooks](https://docs.stripe.com/connect/webhooks) and
[Stripe's webhook guide](https://docs.stripe.com/webhooks).

If a later product explicitly offers payment tracking, it must be designed as a
new bounded context. A Checkout redirect or browser-supplied callback can never be
promoted into payment authority.

## Authenticated agreement handoff

Each accepted proposal produces one immutable merchant agreement resource. The
merchant can use it in either of two modes:

1. `stripe_checkout`: Lets Haggle creates direct-charge Checkout on the connected
   account and includes the opaque agreement identity in Stripe metadata.
2. `merchant_handoff`: Lets Haggle creates no Checkout. The merchant retrieves the
   same resource and constructs its own payment or order flow.

The server-to-server endpoint is scoped to the owning organisation and requires a
merchant integration credential:

```text
GET /api/v1/agreements/{agreement_id}
Authorization: Bearer {merchant_integration_key}
```

The response contains:

- opaque agreement, offer, and session references
- agreement version and acceptance timestamp
- immutable line items, quantities, negotiated integer minor amounts, and totals
- currency, billing mode, recurring interval, and tax treatment
- terms version, canonical terms hash, and quote expiry
- connected account and imported Product references when applicable

It excludes hidden negotiation limits, participant credentials, decrypted contact
details, and mutable Offer state. A credential can read only agreements owned by
its organisation. The merchant uses the opaque agreement reference from Checkout
metadata when processing its own Stripe webhook.

Payment does not answer what a merchant should provision. The agreement endpoint
is therefore a commercial manifest, not a fulfilment instruction or payment-status
API. Merchants map its item and entitlement terms into their own order system.

## First-release restrictions

- one currency per offer and session
- one recurring interval per subscription basket
- recurring flat items plus optional one-time setup items
- no physical goods or shipping
- no existing subscription modifications or prorations
- no coupons or promotion-code stacking
- no customer-supplied Product or Price IDs
- no zero or negative prices unless an explicit free-checkout design is added
- no metered overage Price creation from a negotiated proposal
- no tax-exclusive headline if the target jurisdiction requires a total price

Usage allowances and caps can be part of the deal manifest in the first release,
but the merchant must enforce them. Native Stripe meter configuration can be a
later phase after its lifecycle, corrections, and invoice behavior are designed.

## Tax, invoices, refunds, and disputes

The offer configuration must state whether prices include or exclude applicable
tax and how Stripe Tax is configured on the connected account. The final review
must display all unavoidable charges that can be known at that point. UK CMA
guidance requires complete, accurate total prices and prohibits hiding mandatory
fees until later. See [CMA price transparency guidance](https://www.gov.uk/government/publications/price-transparency-cma209/providing-clear-and-accurate-information-about-prices-summary).

The connected merchant owns:

- tax registrations and tax settings
- invoice identity and descriptors
- cancellation and refund policy
- customer support for the purchased service
- disputes and chargebacks under the selected charge model

Lets Haggle must make those responsibilities explicit during Connect onboarding
and in the customer review. Refunds and cancellations remain in the merchant's
Stripe and order systems. They do not rewrite the Lets Haggle agreement or create
new Session payment state.

## Important failure cases

| Failure                                         | Behavior                                                                                                          |
| ----------------------------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| Product or Price archived before agreement      | Stop new counters using it and ask owner to repair the offer                                                      |
| Product archived after agreement                | Attempt only if current Stripe validation permits it; otherwise enter `checkout_attention` without changing terms |
| Connected account disabled or disconnected      | Pause affected offers and Checkout, preserve audit record                                                         |
| Stripe timeout after POST                       | Retry with the same idempotency key                                                                               |
| Checkout creation validation error              | Record a safe error code, notify owner, expose no Stripe secret detail to customer                                |
| Checkout expired                                | Regenerate only while the agreement itself remains valid                                                          |
| Customer returns from Checkout                   | Keep the agreement in handed-off state; never infer payment from navigation                                       |
| Merchant agreement credential is invalid        | Return no agreement data and record a safe authentication diagnostic                                              |
| Credential belongs to another organisation      | Return the same not-found response used for an unknown agreement                                                  |
| Stripe payer email differs from session contact | Keep the unverified contact address and Stripe billing identity as separate recorded facts                        |
| Amount below currency minimum                   | Domain validation blocks it before agreement or Checkout                                                          |

## Platform monetization

Choose this before building payment requests:

- SaaS subscription charged separately to merchants is simplest.
- An application fee ties Lets Haggle revenue to successful transactions but adds
  refund, tax, fee-disclosure, reporting, and Connect economics work.
- Acting as merchant of record is a materially different business and is outside
  this architecture.

The recommended first release charges the owner a separate Lets Haggle
subscription and does not take an application fee from negotiated transactions.
