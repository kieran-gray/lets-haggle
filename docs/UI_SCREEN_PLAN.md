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

The owner application uses three primary navigation entries:

```text
Home
Haggles
Offers
```

Stripe authorization and catalog refresh live in a SearchCrucible-style Settings
menu at the bottom of the shell. Product and Price selection, origins, terms, and
payment handoff stay in the context of an Offer. This keeps the primary navigation
aligned with the owner's actual work while giving the organisation-wide connection
a stable maintenance home.

| Route                        | Screen                 | Primary job                                       |
| ---------------------------- | ---------------------- | ------------------------------------------------- |
| `/`                          | Owner Home             | Show the next action and own required first setup |
| `/haggles`                   | Haggle inbox           | Find the session that needs a response            |
| `/haggles/[session_id]`      | Owner negotiation room | Accept, counter, decline, or resolve attention    |
| `/offers`                    | Offer library          | Find, create, activate, pause, or retire an offer |
| `/offers/new`                | New Offer flow         | Create a complete draft                           |
| `/offers/[offer_id]`         | Offer flow             | Configure and safely activate an offer            |
| `/offers/[offer_id]/install` | Widget installation    | Copy one loader and connect the exact Offer       |
| `/settings`                  | Redirect               | Send an owner to Stripe connection settings       |
| `/settings/stripe`           | Stripe Settings        | Connect once, refresh catalog, reconnect, or stop |
| `/sign-in`, `/sign-up`       | Clerk authentication   | Authenticate an owner                             |
| `/onboarding/[...index]`     | Owner onboarding       | Select or create the Clerk organization           |

## Island and read-model map

| Island                | Root read model            | DO and realtime scope | Routes or host                      |
| --------------------- | -------------------------- | --------------------- | ----------------------------------- |
| `RequiredStripeSetup` | owner-safe connection list | Organisation          | `/`                                 |
| `HaggleInbox`         | `OwnerHaggleInbox`         | Organisation          | `/haggles`                          |
| `HaggleDesk`          | `OwnerHaggle`              | Session               | `/haggles/[session_id]`             |
| `OfferLibrary`        | owner-safe Offer list      | Organisation          | `/offers`                           |
| `StripeSettings`      | owner-safe connection list | Organisation          | `/settings/stripe`                  |
| `OfferWorkbench`      | `OfferWorkbenchReadModel`  | Organisation          | `/offers/new`, `/offers/[offer_id]` |
| `WidgetInstall`       | owner-safe Offer list      | Organisation          | `/offers/[offer_id]/install`        |
| Customer widget       | role-safe customer Haggle  | Session               | embedded widget                     |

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
- Checkout attention when relevant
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
    checkout_status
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
Splitting these into independent islands would create competing drafts. Stripe
authorization and catalog refresh are deliberately absent from this island.

```text
Product -> Offer details -> Flexibility -> Customer access -> Review
```

New Offers progress sequentially and cannot leave Product until every package
item has a usable selection. Existing Offers open on Review and allow direct
stage navigation. Before first setup completes, product-page routing returns the
owner to Home and its required Stripe dialog. If a returning owner's current
connection later becomes unusable, a new Offer shows one focused handoff to
Stripe Settings instead of a disabled form. Existing Offers and Haggles remain
available. On narrow screens the current stage and sticky action remain prominent
while unsaved state stays mounted in the one island.

`OfferWorkbench` consumes a purpose-built composite `OfferWorkbenchView`:

```text
OfferWorkbenchReadModel
  offer
  stripe_connections[]
    internal connection ID, environment, display name, state, catalog summary
  stripe_catalogs[]
    internal Product and Price IDs plus owner-safe display fields
```

The `GetOfferWorkbench` query composes current Offer, StripeConnection, and
StripeCatalog state. This is still one root read model and one query. The live
preview, blockers, eligible Price filtering, and policy examples are derived
locally and passed to child components. They are not another island or server read
model.

The workbench automatically binds a new Offer to the active usable connection,
preferring live when both environments exist. Product starts with one combined
Product and Price choice across every active positive fixed one-time, monthly, or
yearly Price. The first selection derives the Offer name when blank, currency,
billing cadence, item snapshot, amount, policy bounds, and Checkout connection in
one local update. Additional items are filtered to that established currency and
cadence. Offer details then confirms identity and payment handoff while presenting
Stripe-derived billing fields as source data rather than editable configuration.
A quiet merchant-managed path keeps the package editable and removes Stripe
catalog references. The screen covers `CreateOffer`,
`UpdateOfferConfiguration`, `ActivateOffer`, and `PauseOffer`. Activation presents
the exact baseline, mutable fields, policy examples, origins, currency, cadence,
and terms before the command is available.

### Offer installation

Installation remains inside one Offer rather than becoming primary navigation.
An active Offer's Review stage links to `/offers/[offer_id]/install`. The page
uses the owner-safe Offer list as its one root read model so it can show the
current Offer's lifecycle and origins while also producing one shared loader and
the IDs for every active Offer on a multi-offer page.

The focal output is copy-pasteable code. The default mode installs the accessible
floating launcher for the current Offer and lets the owner choose its corner. A
second mode installs the loader once, copies all active Offer IDs together, and
shows how to connect a merchant-owned button through `window.LetsHaggle.init`.
The page also documents exact-origin setup, a private-window publish check, and
the required CSP sources without exposing private policy or Stripe references.

### 5. Home, Stripe connection, and catalog refresh

Home is a real action-led owner screen, not a readiness redirect. It prioritizes
owner turns, the first Offer, or the existing Offer library, then shows concise
Haggle and Offer counts. Creating or selecting an organisation returns to Home.

Before importing an active fixed one-time, monthly, or yearly Price, Home presents
the connection flow as a non-dismissable full-page dialog. It asks which Stripe
catalog to use, opens Nango authorization, reports account verification and
automatic import inline, and releases directly onto the Home action to create the
first Offer. Closing the OAuth window is recoverable and never masquerades as a
completed connection. Product routes redirect to Home while this first-run
requirement is incomplete. The completion rule is historical so a later
disconnect never locks a returning owner out of their existing work.

Stripe Settings has one focal action based on state: `Connect Stripe`, `Reconnect
Stripe`, `Refresh catalog`, or `Create offer`. It opens Nango authorization,
reports the verified merchant-facing account name, and shows syncing, current, or
attention catalog state. The `Account → Catalog → Offers` rail makes the first-run
handoff explicit. It never exposes the Nango connection ID or raw Stripe account
ID.

Initial authorization requests a Product and Price synchronization. Refresh is an
explicit owner action because Lets Haggle does not consume Product or Price
webhooks. Settings also owns explicit reconnect and disconnect controls. The
previous complete snapshot remains selectable while a refresh is in progress or
needs attention. Product and Price editing remains in Stripe.

## Customer screens

### 6. Launcher and email dialog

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
  bootstrap_grant
  grant_expires_at
```

The Organisation query handler checks the caller's normalized Origin against
private state before returning this response. Hidden policy, allowed-origin list,
creator identity, and connected account details are absent.

The MVP widget uses the fixed Lets Haggle visual system. Offer owners do not
configure widget colors, typography, or shape.

Submission calls the Turnstile gateway and `RequestHaggleSession`. The successful
response issues the scoped customer token and switches the app from
`PublicOfferView` to the session-specific initializing view. Negotiation becomes
available as soon as `HaggleSessionInitialized` is projected. The interface labels
the address as customer supplied and does not pretend submission proves identity.

### 7. Initializing and returning by email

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

### 8. Customer negotiation dialog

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

An editable amount keeps the value from the current proposal visible while the
customer drafts and provides a one-action reset to that value. Public increments
constrain the input without exposing private minimum or maximum amounts.

Waiting, declined, expired, agreement review, Checkout preparation, Checkout ready,
handed off, and Checkout attention are states of this one island. A state
transition changes the focal action without replacing the entire application or
opening a second realtime subscription.

### 9. Agreement and Checkout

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
['org', orgId, 'stripe-connections']
['session', sessionId, 'owner']
['session', sessionId, 'customer']
```

Filters that alter a projection query belong in the key. Purely local display
choices do not.

## Event families and read-model invalidation

| Event family                              | Organisation models affected                                  | Session models affected                |
| ----------------------------------------- | ------------------------------------------------------------- | -------------------------------------- |
| Organisation and notification preferences | owner shell state                                             | None                                   |
| Stripe connection                         | `StripeSettings`, `OfferWorkbenchReadModel`                   | None                                   |
| Stripe catalog                            | `StripeSettings`, `OfferWorkbenchReadModel`                   | None                                   |
| Offer lifecycle and configuration         | Offer library, `OfferWorkbenchReadModel`, public offer        | None for already initialized sessions  |
| SessionRequest and owner summary          | `OwnerInboxView`, active-session counts in `OfferLibraryView` | None                                   |
| Customer resume and notification          | Summary update only                                           | owner, customer, and diagnostics views |
| Proposal, turn, decline, close, expiry    | Summary update only                                           | owner, customer, and diagnostics views |
| Agreement and Checkout                    | Summary update only                                           | owner, customer, and diagnostics views |

An Offer update changes future public bootstrap and session authorization but
does not mutate a Session DO's frozen offer snapshot. The table makes that
separation visible in frontend invalidation as well as domain logic.

## Required action coverage

| Required action                          | Primary surface                   | Committed state shown by                 |
| ---------------------------------------- | --------------------------------- | ---------------------------------------- |
| Sign in and establish owner organization | Clerk pages and onboarding        | authenticated Astro shell                |
| Connect and complete Stripe setup        | required Home dialog              | owner-safe connection list               |
| Synchronize and inspect Products/Prices  | Stripe Settings and Package stage | `OfferWorkbenchReadModel`                |
| Create and edit an offer                 | Offer Workbench                   | `OfferWorkbenchView`                     |
| Set policy, terms, and allowed origins   | Offer flow                        | `OfferWorkbenchReadModel`                |
| Activate, pause, or retire an offer      | Offer Workbench and Offer library | workbench and library views              |
| Submit email and Turnstile               | Customer launcher dialog          | initializing, then active customer view  |
| Receive and open actionable owner alert  | Email deep link, Haggle inbox     | `OwnerInboxView`, then `OwnerHaggleView` |
| Receive or resend customer resume link   | Active customer session           | `CustomerHaggleView`                     |
| Make a customer or owner counteroffer    | Role-specific negotiation room    | role-specific session view               |
| Accept the exact current proposal        | Role-specific negotiation room    | agreement in both role-specific views    |
| Decline, close, or expire                | Negotiation room and scheduler    | session views and owner inbox summary    |
| Prepare or regenerate Checkout           | Customer and owner session state  | role-specific session view               |
| Inspect delivery or integration trouble  | Owner room and hidden diagnostics | owner and diagnostics views              |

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
