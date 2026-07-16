# Web app screen and read-model plan

## Purpose

This document plans the Lets Haggle owner dashboard, customer widget, and
first-party session fallback before frontend implementation. It uses the copied
SearchCrucible Astro SSR and custom React island architecture.

The boundary is deliberate:

> One island owns one interaction lifetime and consumes one purpose-built read
> model. A page may contain more than one island, and one read model may combine
> projections from several aggregates in the same Durable Object.

This is not a requirement for one read model per route. Static Astro shells,
navigation, explanatory copy, and local presentation components do not need read
models. Shared unsaved state is a reason to keep a surface in one island.

## Product exploration

### Domain

- bilateral trade rather than a checkout form
- two offer trays converging on one current deal
- an immutable proposal ledger
- a turn token showing who can act
- a sealed agreement manifest
- a merchant catalog with eligible products and prices
- an actionable response inbox
- a secure handoff from agreement to payment

### Color world

- charcoal and graphite for the trading-table ground
- warm paper for proposals and agreement summaries
- soft black ink for contractual detail
- mineral blue for the primary action and customer authorship
- muted brass for negotiable values and attention
- bottle green for mutual agreement and confirmed payment
- kiln rust for destructive, expired, or blocked states
- fog grey for inactive and historical information

These names describe the world, not literal CSS values. The implementation maps
them onto DaisyUI semantic tokens and never hardcodes colors. `primary` carries
the active action and customer authorship, `warning` is reserved for commercial
attention, `success` means a committed positive state, and `error` means a real
block or destructive outcome. The owner side remains neutral rather than adding
another decorative role color.

### Signature: the Deal Spine

The signature element is the **Deal Spine**, a compact central strip where the two
offer trays converge. It always answers four questions:

1. Which proposal version is current?
2. Who authored it?
3. Whose turn is it?
4. What are the exact one-time and recurring totals?

It appears in the customer dialog, owner negotiation room, owner inbox row,
Offer Workbench preview, and final agreement receipt. Its information order and
money formatting remain stable in every context. On narrow screens it becomes a
sticky horizontal strip above the action bar.

### Defaults to reject

- A generic CRM data table becomes a proposal-led inbox ordered by actionability.
- A chat transcript becomes immutable proposal cards with short optional notes.
- A SaaS pricing-card wizard becomes a bilateral basket workbench with live totals.
- A stock terminal becomes a restrained contractual table with no flashing data.
- A game inventory with rarity colors becomes a neutral product tray where color
  only carries status or authorship.

## Visual system to carry forward

Reuse the tested SearchCrucible layout, theme, feedback, and form conventions,
then retheme their semantics for Lets Haggle:

- Rename the two theme tokens to `lets-haggle` and `lets-haggle-dark` when the
  project rename reaches the theme layer.
- Keep borders plus subtle surface tints for depth. Do not add floating card
  shadows.
- Keep `rounded-field` for controls, `rounded-box` for panels, and the sharp
  quarter-rem base radius.
- Keep the 4px spacing grid, compact 1.2 type scale, JetBrains Mono, tabular money,
  and uppercase tracked micro-labels.
- Inputs and editable offer trays use a slightly inset surface. Immutable
  proposals use the warm-paper semantic surface.
- Each screen has one dominant action or decision. Secondary status and audit
  information moves into rails, drawers, or details panels.
- Motion is limited to state transitions, proposal arrival, and focus movement.
  Reduced-motion mode removes all nonessential movement.

The negotiation screen can feel game-like through spatial exchange, turn-taking,
and the Deal Spine. It must not use countdown pressure, fake presence, celebratory
loops, rarity glows, or casino sound and motion.

## Information architecture

The owner application uses four primary navigation entries:

```text
Haggles
Offers
Catalog
Settings
```

Install instructions remain within an offer. Stripe and notification preferences
live under Settings. This keeps navigation aligned with the owner's actual verbs:
respond, configure, inspect, and connect.

| Route                         | Screen                        | Primary job                                        |
| ----------------------------- | ----------------------------- | -------------------------------------------------- |
| `/`                           | Redirect                      | Send an authenticated owner to `/haggles`          |
| `/haggles`                    | Haggle inbox                  | Find the session that needs a response             |
| `/haggles/[session_id]`       | Owner negotiation room        | Accept, counter, decline, or resolve attention     |
| `/offers`                     | Offer library                 | Find, create, activate, pause, or retire an offer  |
| `/offers/new`                 | New Offer Workbench           | Create a complete draft                            |
| `/offers/[offer_id]`          | Offer Workbench               | Configure and safely activate an offer             |
| `/offers/[offer_id]/install`  | Install and test              | Authorize origins and verify the embed             |
| `/catalog`                    | Stripe catalog                | Inspect synced products and eligible prices        |
| `/settings/stripe`            | Stripe setup                  | Connect Stripe and resolve account readiness       |
| `/settings/notifications`     | Notification settings         | Choose where and when owner alerts arrive          |
| `/debug/haggles/[session_id]` | Session diagnostics           | Inspect effects and integration routing            |
| `/h/[session_id]`             | Customer first-party fallback | Resume the same customer session outside the embed |
| `/sign-in`, `/sign-up`        | Clerk authentication          | Authenticate an owner                              |
| `/onboarding`                 | Owner onboarding              | Create or select the owning Clerk organization     |

The hidden debug route is valuable for the hackathon. It makes queue, webhook,
notification, and Checkout progress visible without crowding the product screen.

## Island and read-model map

| Island                  | Read model                 | DO and realtime scope | Routes or host                      |
| ----------------------- | -------------------------- | --------------------- | ----------------------------------- |
| `HaggleInbox`           | `OwnerInboxView`           | Organisation          | `/haggles`                          |
| `OwnerHaggleSession`    | `OwnerHaggleView`          | Session               | `/haggles/[session_id]`             |
| `OfferLibrary`          | `OfferLibraryView`         | Organisation          | `/offers`                           |
| `OfferWorkbench`        | `OfferWorkbenchView`       | Organisation          | `/offers/new`, `/offers/[offer_id]` |
| `OfferInstall`          | `OfferInstallView`         | Organisation          | `/offers/[offer_id]/install`        |
| `StripeCatalog`         | `StripeCatalogView`        | Organisation          | `/catalog`                          |
| `StripeSetup`           | `StripeSetupView`          | Organisation          | `/settings/stripe`                  |
| `NotificationSettings`  | `NotificationSettingsView` | Organisation          | `/settings/notifications`           |
| `SessionDiagnostics`    | `SessionDiagnosticsView`   | Session               | `/debug/haggles/[session_id]`       |
| `CustomerHaggleSession` | `CustomerHaggleView`       | Session               | Widget iframe, `/h/[session_id]`    |

The widget bootstrap is not an Astro island. Its small loader and iframe app use a
sanitized `PublicOfferView` before session creation, then replace that query with
`CustomerHaggleView` after a session token exists. They follow the same one-root-
model discipline.

## Owner screens

### 1. Haggle inbox

The inbox opens on **Your turn**, not an undifferentiated list. The focal row is
the oldest actionable proposal within the merchant's stated response window.

Each row contains:

- Offer name and masked customer-supplied contact address
- a persistent `Unverified contact` label
- current recurring and one-time totals
- amount and item delta from the configured baseline
- proposal version and author
- turn, last activity time, and response expectation
- Checkout, payment, or fulfillment attention when relevant
- one plain next action such as `Review counteroffer` or `Open Checkout issue`

Tabs or compact filters cover `Your turn`, `Needs attention`, `Waiting`, `Paid`,
and `Closed`. The count in each filter comes from the same view, so the page does
not coordinate separate counter queries.

`HaggleInbox` consumes `OwnerInboxView`:

```text
OwnerInboxView
  counts_by_bucket
  rows[]
    session_id
    offer_id, offer_name
    customer_contact_display, contact_address_status
    lifecycle_status, attention_reason
    turn, current_author
    proposal_version
    one_time_total, recurring_total, currency, cadence
    baseline_delta
    changed_item_count
    last_activity_at, response_expected_by
    checkout_status, payment_status, fulfillment_status
  next_cursor
  projected_at
```

The model is projected in the Organisation DO from SessionRequest events and
complete monotonic summaries sent by Session DO effects. It is a navigation and
triage model only. It cannot authorize a negotiation command.

States include skeleton rows, first-offer guidance, no matches for a filter,
background refresh, stale realtime with a visible reconnect action, and a row
that has just moved to another bucket.

### 2. Owner negotiation room

This is the product's main screen. The current proposal and its diff are visible
before customer metadata or history.

```text
┌──────────────────────────────── session status and presence ────────────────┐
│ CUSTOMER TRAY            │ DEAL SPINE             │ OWNER ACTION TRAY       │
│ current item manifest    │ proposal v4            │ accept this offer       │
│ diff from prior offer    │ their offer, your turn │ make a counteroffer     │
│ optional customer note   │ £89 / month            │ decline                 │
├──────────────────────────┴────────────────────────┴─────────────────────────┤
│ proposal ledger and exact agreement or Checkout status                     │
└─────────────────────────────────────────────────────────────────────────────┘
```

On mobile, the current proposal appears first, the Deal Spine and relevant action
remain sticky, and the proposal ledger follows. Presence is quiet metadata, not a
promise that the other person is watching.

`OwnerHaggleSession` consumes `OwnerHaggleView` directly from the Session DO:

```text
OwnerHaggleView
  session_id, session_version
  offer_snapshot_name
  customer_contact_display, contact_address_status
  lifecycle_status, turn, presence
  current_proposal
  diff_from_previous, diff_from_baseline
  allowed_actions
  proposal_ledger[]
  agreement
  checkout_status
  payment_status
  fulfillment_status
  notification_status
  session_deadline, response_expected_by
  stale_reason
```

`allowed_actions` is computed by the role-sanitized Session query from committed
state. The browser still sends the expected session and proposal versions, and the
aggregate decides again. Hidden floors, policy limits, encrypted destinations,
and raw Stripe references never enter this model.

The island issues `MakeCounterProposal`, `AcceptProposal`, `DeclineHaggleSession`,
`CloseHaggleSession`, and `RequestCheckoutRegeneration`. A mutation returning 204
does not update the proposal optimistically. The action button enters a local
submitting state until the exact realtime snapshot arrives or the command result
requires a refetch.

### 3. Offer library

The library is a compact operational grid, not a marketing pricing grid. Draft and
blocked offers emphasize the next setup action. Active offers emphasize install
health and current haggle count.

`OfferLibrary` consumes `OfferLibraryView`:

```text
OfferLibraryView
  counts_by_status
  offers[]
    offer_id, name, lifecycle_status, config_version
    baseline totals and cadence
    selected_item_count, allowed_origin_count
    activation_readiness, blocker_codes
    active_session_count, your_turn_count
    embed_health, updated_at
  next_cursor
```

The island can create a draft, open an offer, pause an active offer, or retire an
inactive offer. Pause and retire use explicit confirmations because they prevent
new sessions. Existing sessions remain unchanged and the confirmation says so.

### 4. Offer Workbench

The workbench is one large island because catalog selection, policy editing,
origins, terms, totals, validation, and customer preview share unsaved form state.
Splitting these into independent islands would create competing drafts.

```text
┌ CONFIGURATION RAIL ────┬ LIVE DEAL CANVAS ─────────────┬ READINESS RAIL ────┐
│ identity and terms     │ baseline offer tray           │ Stripe status       │
│ products and quantity │ Deal Spine preview             │ policy test matrix  │
│ negotiable controls   │ customer counter preview       │ activation blockers │
│ private policy        │ totals and visible terms       │ save and activate   │
│ exact origins         │ responsive widget preview      │ install next step   │
└────────────────────────┴────────────────────────────────┴────────────────────┘
```

Desktop proportions start near `20rem / minmax(0, 1fr) / 18rem`. On smaller
screens the three regions become `Configure`, `Preview`, and `Readiness` tabs,
while unsaved state remains mounted in the one island.

`OfferWorkbench` consumes a purpose-built composite `OfferWorkbenchView`:

```text
OfferWorkbenchView
  offer_id, lifecycle_status, config_version
  editable_offer_config
  catalog_choices[]
  stripe_readiness
  activation_readiness, blocker_codes
  policy_test_cases[]
  projected_public_preview
  install_readiness
  last_saved_at
```

Its Organisation projector reacts to Offer, StripeConnection, and StripeCatalog
events. This is still one read model and one query. The live preview of unsaved
form input is derived locally and passed to child components. It is not another
island or server read model.

The screen covers `CreateOffer`, `UpdateOffer`, `ActivateOffer`, `PauseOffer`, and
`RetireOffer`. Activation always presents the exact public baseline, mutable
fields, minimum and maximum policy examples, origins, currency, cadence, and terms
before the command is available.

### 5. Install and test

The install page focuses on one tested embed, not a wall of integration options.
The owner can add exact HTTPS origins, copy the loader snippet, launch a sandbox
preview, and see whether the latest public projection is available.

`OfferInstall` consumes `OfferInstallView`:

```text
OfferInstallView
  offer_id, offer_name, lifecycle_status, config_version
  allowed_origins[]
  loader_snippet
  iframe_url, first_party_fallback_url
  projected_public_version
  checks[]
    code, status, explanation, next_action
```

Origin edits dispatch `UpdateOffer`. The query keeps private origins on this
authenticated page only. The public widget query receives an allow decision, not
the list. A test request uses the same bootstrap path as production and reports
the normalized origin it actually sent.

### 6. Stripe setup

The Stripe page has one focal action based on state: `Connect Stripe`, `Continue
setup`, `Sync catalog`, or `Resolve in Stripe`.

`StripeSetup` consumes `StripeSetupView`:

```text
StripeSetupView
  connection_status, mode
  connected_account_display
  charges_enabled, payouts_enabled
  capability_statuses[]
  requirement_summary
  onboarding_attempt_status, onboarding_link_expires_at
  route_registration_status
  catalog_sync_status, last_catalog_sync_at
  product_count, eligible_price_count
  next_action
```

It dispatches `RequestStripeOnboarding` and `RequestStripeCatalogSync`. The page
does not infer readiness from a Connect return URL. Verified Account webhooks and
the resulting Organisation events drive this view.

### 7. Catalog

The catalog is a bounded, read-only view of the Stripe snapshot Lets Haggle can
actually use. Filters include active status, currency, recurring cadence, and
eligibility. Unsupported prices explain why they are unavailable.

`StripeCatalog` consumes `StripeCatalogView`:

```text
StripeCatalogView
  sync_status, source_version, synced_at
  products[]
    product_id, name, active
    prices[]
      price_id, active, currency, amount, cadence
      eligibility, ineligibility_reasons
  active_filters
  next_cursor
```

The only mutation is `RequestStripeCatalogSync`. Product and Price editing remains
in Stripe for the first release.

### 8. Notification settings

This screen establishes where instant owner alerts go and how much email is
useful. It never accepts an arbitrary unverified destination as ready.

`NotificationSettings` consumes `NotificationSettingsView`:

```text
NotificationSettingsView
  verified_owner_destination_display
  destination_status
  notify_on_session_request
  notify_on_customer_counter
  notify_on_checkout_attention
  notify_on_payment
  quiet_hours
  last_delivery_summary
```

The MVP uses the Clerk-verified owner email. A later custom destination needs its
own verification command, events, effects, and status fields before this island
can select it.

### 9. Session diagnostics

The hidden diagnostics screen is a separate island because its data volume,
authorization, and refresh needs differ from the negotiation room.

`SessionDiagnostics` consumes `SessionDiagnosticsView`:

```text
SessionDiagnosticsView
  session_id, aggregate_version, projected_version
  effect_ledger[]
    effect_type, idempotency_key, status, attempts, updated_at
  notification_deliveries[]
  checkout_attempts[]
  stripe_webhook_receipts[]
  owner_summary_delivery
  scheduler_deadlines[]
```

It exposes safe identifiers and status, not plaintext email, tokens, full provider
payloads, or hidden negotiation policy.

## Customer screens

### 10. Launcher and email dialog

The merchant either installs the provided button or calls `open()` from its own
button. The launcher opens a centered modal on desktop and a full-height sheet on
small screens. The first view includes merchant identity, a concise baseline, the
fixed-price path, email purpose copy, and Turnstile on submission.

The iframe app consumes `PublicOfferView`:

```text
PublicOfferView
  offer_id, config_version
  merchant_display
  offer_name, public_description
  baseline_proposal
  negotiable_field_hints
  response_expectation
  public_terms_summary
  theme_tokens
  bootstrap_grant
  grant_expires_at
```

The Organisation query handler checks the caller's normalized Origin against
private state before returning this response. Hidden policy, allowed-origin list,
creator identity, and connected account details are absent.

Submission calls the Turnstile gateway and `RequestHaggleSession`. The successful
response issues the scoped customer token and switches the app from
`PublicOfferView` to the session-specific initializing view. Negotiation becomes
available as soon as `HaggleSessionInitialized` is projected. The interface labels
the address as customer supplied and does not pretend submission proves identity.

### 11. Initializing and returning by email

The short initialization wait is local transitional state in
`CustomerHaggleSession`, not another island or projection. After the Organisation
command returns `session_id`, the island retries its one `CustomerHaggleView` query
until the Session DO initialization effect has committed. It then transitions
directly to the customer's first turn. Email delivery does not block the
transition.

The session view says where the transactional resume link was sent in a masked
form and when another can be requested. It dispatches
`RequestCustomerResumeLink`. Consuming the emailed link uses the first-party route
and `ResumeCustomerSession`, rotates the participant token version, then renders
the current session from the same read model. This restores access; it does not
verify identity or activate the negotiation.

### 12. Customer negotiation dialog

The active view mirrors the owner room but gives editing space to the customer
only on their turn. It starts with the current proposal, Deal Spine, and two clear
paths: `Accept this package` or `Make a counteroffer`.

`CustomerHaggleSession` consumes `CustomerHaggleView` from the Session DO:

```text
CustomerHaggleView
  session_id, session_version
  merchant_display, offer_snapshot_name
  customer_contact_display, contact_address_status
  lifecycle_status, turn, presence
  current_proposal
  diff_from_previous, diff_from_baseline
  editable_constraints
  allowed_actions
  customer_safe_proposal_ledger[]
  agreement
  checkout_status, checkout_url_available
  notification_status, resume_link_available_at
  session_deadline, response_expected_by
```

This is deliberately not the owner view with fields hidden in React. It is a
separate role-sanitized query model. `editable_constraints` describes public
controls, not private floors. The aggregate remains the authority when
`MakeCounterProposal`, `AcceptProposal`, `DeclineHaggleSession`, or
`RequestCheckoutRegeneration` arrives.

Waiting, declined, expired, agreement review, Checkout preparation, Checkout ready,
handed off, and Checkout attention are states of this one island. A state
transition changes the focal action without replacing the entire application or
opening a second realtime subscription.

### 13. Agreement and Checkout

Once both parties accept the same proposal version, editing disappears. The Deal
Spine expands into an `AgreementManifest` with products, quantities, one-time and
recurring totals, cadence, usage and overage terms, tax treatment, cancellation
terms, agreement version, and terms hash display.

Checkout preparation is honest asynchronous state. The customer opens
Stripe-hosted Checkout in a top-level page only after `CheckoutPrepared` appears.
The handoff copy says that payment is managed by the merchant. A return route never
claims that payment succeeded. The owner room shows the same agreement and
Checkout handoff state through its own role-safe model.

## Presentation components, not islands

These components receive props from their owning island and never start their own
queries:

- `DealSpine`
- `OfferTray`
- `ProposalDiff`
- `ProposalLedger`
- `MoneyStack`
- `TurnToken`
- `LifecycleChip`
- `AgreementManifest`
- `ReadinessRail`
- `EffectStatusRail`

Keeping them query-free lets the same Deal Spine render in the workbench preview,
inbox, both participant views, and agreement without coupling those screens to one
large read model.

## Query, SSR, and realtime rules

1. Every island has one root `QuerySpec` and one root TanStack query. Child
   components receive selected fields through props.
2. The Astro page performs the same descriptor query during SSR and passes
   `initialData` through the copied `<Island>` boundary.
3. Organisation models use the Organisation websocket and exact change-set query
   snapshots. Session models use a new session-scoped websocket authorized for the
   owner or participant role.
4. Extend the copied realtime scope from Organisation and Workspace to
   Organisation and Session. Do not disguise Session as Workspace in the new wire
   contract.
5. `OfferWorkbenchView` is allowed to react to several Organisation aggregate
   event families because it is a screen-specific projection inside the same DO.
6. The owner inbox remains eventually synchronized across DOs. Opening a session
   switches to the strongly consistent Session query before any action is offered.
7. Public offer bootstrap has no realtime subscription. A grant is short-lived,
   version-bound, and checked against aggregate state again during session request.
8. Mutations return an ID or no content. The island displays committed domain
   state only after query or realtime confirmation.
9. `DataView` patterns cover initial loading, query failure, empty state, stale
   retained data, and background refresh without blanking the current proposal.

Recommended query-key roots are:

```text
['org', orgId, 'haggles', 'inbox', filters]
['org', orgId, 'offers', filters]
['org', orgId, 'offer-workbench', offerId]
['org', orgId, 'offer-install', offerId]
['org', orgId, 'stripe', 'setup']
['org', orgId, 'stripe', 'catalog', filters]
['org', orgId, 'notification-settings']
['session', sessionId, 'owner']
['session', sessionId, 'customer']
['session', sessionId, 'diagnostics']
```

Filters that alter a projection query belong in the key. Purely local display
choices do not.

## Event families and read-model invalidation

| Event family                              | Organisation models affected                                               | Session models affected                |
| ----------------------------------------- | -------------------------------------------------------------------------- | -------------------------------------- |
| Organisation and notification preferences | `NotificationSettingsView`                                                 | None                                   |
| Stripe connection                         | `StripeSetupView`, `OfferWorkbenchView`                                    | None                                   |
| Stripe catalog                            | `StripeSetupView`, `StripeCatalogView`, `OfferWorkbenchView`               | None                                   |
| Offer lifecycle and configuration         | `OfferLibraryView`, `OfferWorkbenchView`, `OfferInstallView`, public offer | None for already initialized sessions  |
| SessionRequest and owner summary          | `OwnerInboxView`, active-session counts in `OfferLibraryView`              | None                                   |
| Customer resume and notification          | Summary update only                                                        | owner, customer, and diagnostics views |
| Proposal, turn, decline, close, expiry    | Summary update only                                                        | owner, customer, and diagnostics views |
| Agreement and Checkout                    | Summary update only                                                        | owner, customer, and diagnostics views |
| Payment and fulfillment                   | Summary update only                                                        | owner, customer, and diagnostics views |

An Offer update changes future public bootstrap and session authorization but
does not mutate a Session DO's frozen offer snapshot. The table makes that
separation visible in frontend invalidation as well as domain logic.

## Required action coverage

| Required action                          | Primary surface                        | Committed state shown by                   |
| ---------------------------------------- | -------------------------------------- | ------------------------------------------ |
| Sign in and establish owner organization | Clerk pages and onboarding             | authenticated Astro shell                  |
| Choose verified owner notifications      | Notification settings                  | `NotificationSettingsView`                 |
| Connect and complete Stripe setup        | Stripe setup                           | `StripeSetupView`                          |
| Synchronize and inspect Products/Prices  | Stripe setup and Catalog               | `StripeSetupView`, `StripeCatalogView`     |
| Create and edit an offer                 | Offer Workbench                        | `OfferWorkbenchView`                       |
| Set policy, terms, and allowed origins   | Offer Workbench and Install            | workbench and install views                |
| Activate, pause, or retire an offer      | Offer Workbench and Offer library      | workbench and library views                |
| Install and test the widget              | Install                                | `OfferInstallView`, then `PublicOfferView` |
| Submit email and Turnstile               | Customer launcher dialog               | initializing, then active customer view    |
| Receive and open instant owner alert     | Email deep link, Haggle inbox          | `OwnerInboxView`, then `OwnerHaggleView`   |
| Receive or resend customer resume link   | Active customer session                | `CustomerHaggleView`                       |
| Make a customer or owner counteroffer    | Role-specific negotiation room         | role-specific session view                 |
| Accept the exact current proposal        | Role-specific negotiation room         | agreement in both role-specific views      |
| Decline, close, or expire                | Negotiation room and scheduler         | session views and owner inbox summary      |
| Prepare or regenerate Checkout           | Customer and owner session state       | role-specific session view                 |
| Confirm payment from webhook             | Agreement status in both session views | role-specific session view                 |
| Inspect delivery or integration trouble  | Owner room and hidden diagnostics      | owner and diagnostics views                |

## Implementation order

1. Add the query DTOs and empty projectors for `OfferLibraryView`,
   `OfferWorkbenchView`, `OwnerInboxView`, and both role-specific Session views.
2. Extend the copied descriptor, query-key, and realtime layers with Organisation
   and Session scopes before building product islands.
3. Build the Offer Workbench and customer public preview with local sample state.
   This establishes the Deal Spine and proposal primitives once.
4. Build the customer initializing, active, and email-resume states against
   `CustomerHaggleView`.
5. Reuse those primitives for `OwnerHaggleSession`, then add `OwnerInboxView`.
6. Add Stripe setup, catalog, install, and notification settings around the
   end-to-end negotiation.
7. Add Session diagnostics last, before the demo rehearsal, so every external
   effect can be explained and recovered visibly.

For hackathon scope, an unimplemented secondary screen may use a typed placeholder
read model. The customer request, owner deep link, proposal exchange, agreement,
Checkout, and webhook-confirmed payment path must use real projections and
realtime state end to end.
