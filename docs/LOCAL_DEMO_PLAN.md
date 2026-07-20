# Full local judge demo

> Status: ready to implement, 2026-07-17.

## Outcome

`npm run demo` should start a complete, deterministic Lets Haggle environment
without credentials, account creation, remote APIs, or manual seed steps. A judge
should be able to:

1. browse a credible merchant pricing page;
2. choose a package and press an inline `Haggle with me` button;
3. open a real customer Haggle through the widget;
4. see the Session appear in the real owner inbox;
5. counter from the real owner negotiation room;
6. receive that counter in the customer view through realtime transport;
7. seal one exact agreement;
8. open a local Stripe Checkout mirror built from that agreement;
9. inspect Offers, Stripe Settings, catalog refresh, onboarding, notifications,
   and recovery states in the owner product.

The local environment must demonstrate the final product architecture, not a
second mock application. Organisation and HaggleSession commands, events,
projectors, effects, queues, role-safe queries, and WebSockets remain real.
Only external systems are simulated.

## Non-negotiables

- No secret, `.dev.vars`, Clerk account, Stripe account, Nango account, Turnstile
  key, email provider, or network connection is required.
- The primary customer and owner journey works manually. It does not use the
  current automatic owner counter.
- The merchant owns the button placement. The `Haggle with me` button sits in the
  selected package action area and no floating launcher is rendered.
- Local owner access does not weaken production Clerk authentication.
- Local customer access still exercises a bootstrap grant, a server-side
  verification result, and a scoped participant token.
- Seed data enters through commands and integration-result boundaries. Do not
  insert projected rows, edit event tables, add a migration, or bump a schema
  version for the demo.
- Checkout is built from the frozen agreement. The return screen never says
  payment succeeded.
- Restarting the demo gives a clean, repeatable story.
- The primary path takes no more than three and a half minutes without narration.

## Experience brief

### Human, task, and feel

The primary human is a judge with a few minutes, no product context, and no
patience for setup. Their task is to understand the complete value exchange:

```text
merchant package -> customer proposal -> owner decision -> exact agreement -> payment handoff
```

The experience should feel calm, responsive, and commercially credible. It should
not feel like a developer fixture, a chat bot, a pricing gimmick, or a simulated
stock exchange.

### Hierarchy

Each screen has one focal decision:

1. Merchant page: choose a package.
2. Selected package: haggle or continue at the listed price.
3. Customer dialog: open the private negotiation.
4. Active Haggle: accept or make one complete counterproposal.
5. Owner room: accept, counter, or decline the exact current proposal.
6. Agreement: inspect the frozen manifest.
7. Handoff: deliberately open merchant Checkout.

The exact total, what may move, and whose turn it is remain visible throughout.
Secondary history, diagnostics, notification state, and demo controls stay quiet
until requested.

### Visual system

The merchant site has its own Northline Studio identity. Lets Haggle keeps the
existing trading-table system so the product boundary is obvious:

- warm paper and soft graphite surfaces;
- mineral blue for the customer side;
- muted brass for negotiable values;
- bottle green for agreement;
- kiln rust only for attention and destructive states;
- IBM Plex Sans for product navigation and explanatory text;
- JetBrains Mono for money, versions, hashes, and compact labels;
- a 4px spacing base, 4px radii, borders and surface shifts instead of floating
  shadows.

The interface signature is one Deal Spine shared across customer, owner, and
agreement views. The exact proposal should appear to travel from the merchant
page into the customer tray, across to the owner, into a sealed manifest, and
finally into Checkout.

## Demo modes

The local environment has three prepared scenarios. Scenario selection belongs
to the local demo conductor and is not a product setting.

| Scenario        | Default | Purpose                                                                                                                      |
| --------------- | ------- | ---------------------------------------------------------------------------------------------------------------------------- |
| Ready to haggle | Yes     | The three-minute customer and owner story with Stripe and an active Offer already prepared.                                  |
| First-run owner | No      | The required Stripe setup dialog, mock OAuth install, automatic catalog import, first Offer creation, and Settings controls. |
| Recovery lab    | No      | Resume email, notification attention, reconnect, stale command, Checkout attention, and regeneration rehearsals.             |

The ready scenario is the judge path. First-run setup is available in one click,
but it must not consume the primary demonstration.

## Primary judge path

| Time | Surface             | Judge action                                                                        | Product proof                                                                |
| ---: | ------------------- | ----------------------------------------------------------------------------------- | ---------------------------------------------------------------------------- |
| 0:00 | Northline Studio    | Compare three pricing options and select Annual programme.                          | Lets Haggle fits a real merchant purchase path.                              |
| 0:20 | Selected package    | Press `Haggle with me`.                                                             | Merchant-owned inline entry, no floating launcher.                           |
| 0:35 | Customer dialog     | Use the prefilled demo contact and open a Haggle.                                   | Origin grant, verification, Session request, participant token.              |
| 0:55 | Customer Deal Spine | Add Priority turnaround or change allowed amounts, then send the complete proposal. | Zero-baseline add-ons, server policy, checked totals, immutable proposal v2. |
| 1:20 | Owner inbox         | Open the new `Your turn` row.                                                       | Organisation projection and owner-safe realtime summary.                     |
| 1:35 | Owner room          | Review the diff and send a £9,600 counter.                                          | Real owner command, Session serialization, proposal v3.                      |
| 2:00 | Customer dialog     | See the counter arrive without refreshing, then accept it.                          | Two-party WebSocket update and exact-version acceptance.                     |
| 2:25 | Agreement           | Inspect the sealed £9,600 manifest and terms reference.                             | Immutable agreement and role-safe projections.                               |
| 2:45 | Checkout mirror     | Open merchant Checkout and compare every line.                                      | Queue-backed Checkout creation from the frozen agreement.                    |
| 3:10 | Owner room          | See the same agreement and Checkout-ready state.                                    | Shared commercial fact without a false paid state.                           |

### Expected primary proposal

The active baseline is:

| Item                      | Baseline | Customer may                            |
| ------------------------- | -------: | --------------------------------------- |
| Creative studio retainer  |   £6,500 | Suggest an allowed unit amount          |
| Post-production allowance |   £3,500 | Suggest an allowed unit amount          |
| Priority turnaround       |       £0 | Add it for £2,000 or suggest an amount  |
| Total                     |  £10,000 | Build one complete replacement proposal |

The rehearsed customer proposal leaves Priority turnaround out and offers £9,000
for the included package. The owner counters at £9,600. The customer accepts
proposal v3. Exact server totals and policy enforcement remain authoritative, so
the demo also works if the judge adds the optional product or chooses different
valid values.

## Merchant page

### Page composition

The merchant page is a credible Northline Studio service page, not a widget test
bed. Desktop uses an editorial introduction on the left and a package selector
with a persistent selected-package manifest on the right. Mobile stacks the same
content and keeps the action with the selected manifest.

The three options are compact selectable rows rather than a generic equal-card
SaaS grid:

```text
NORTHLINE / STUDIO

Build a year of work with one studio.

  Project sprint                         £4,800 + add-ons
  Campaign system                        £8,400 + add-ons
● Annual studio programme              £10,000 + add-on

  Selected package
  Creative studio retainer               £6,500
  Post-production allowance              £3,500
  Priority turnaround             add-on +£2,000
  ------------------------------------------------
  Starting price                       £10,000

  [ Haggle with me ]
```

`Haggle with me` opens the selected Offer. Starting prices include only baseline
products, while zero-quantity optional products stay visible as priced add-ons.
Package changes update the manifest and the Offer handle used by the embed
controller.

### Embed contract

The loader needs a true merchant-controlled entry mode:

- initialize an Offer without rendering the built-in launcher;
- return a handle with `open`, `close`, and `destroy`;
- allow the merchant's inline button to call `open`;
- retain lazy loading, fixed product styling, accessibility, and deduplication;
- render no hidden or off-screen floating button.

The current in-memory demo server and automatic owner response are replaced. The
merchant page loads the real widget bundle and talks to the local Widget Worker.

## Customer experience

### Entry

The first dialog view shows the merchant, selected package, complete baseline,
which values can move, response expectation, and the fixed-price path before
asking for contact information.

In local mode:

- `judge@northline.demo` is prefilled but editable;
- the verification row says `Local verification ready`;
- submitting still obtains and consumes a server-verified demo token;
- the address remains labelled `Customer supplied, not verified`;
- a brief initialization state is shown only while the real Session effect
  commits.

### Active negotiation

The active view uses the same Deal Spine and proposal editor as the deployed
widget:

- current proposal and exact total first;
- `Your turn` or `Northline's turn` in the center;
- only allowed controls become editable;
- sending creates a complete proposal and states that the sender accepts it;
- a concise diff appears before the primary action;
- proposal history is available but collapsed;
- closing and reopening restores the current local participant session.

There is no fake typing, owner-presence claim, countdown, or automatic counter.

### Agreement and handoff

Acceptance removes every editing control. The agreement view shows:

- proposal and agreement versions;
- items, quantities, exact amounts, total, and cadence;
- accepted by and accepted at;
- offer config version, terms URL, and shortened hash;
- Checkout preparing, ready, attention, or merchant-managed state.

The Checkout button opens a top-level local Stripe mirror. Copy says that the
merchant manages payment, receipts, fulfilment, and webhooks. Returning to the
merchant page shows `Checkout opened`, never `Paid`.

## Owner experience

The local owner desk is the real Astro application with the real Home, Haggles,
Offers, Offer Workbench, and Stripe Settings islands. Local composition replaces
Clerk chrome with a compact identity block:

```text
Northline Studio
Demo owner · local only
```

It does not render empty Clerk components, sign-in pages, an organisation
switcher, or a fake copy of the dashboard.

### Ready scenario

Home opens with:

- one newly created customer proposal as the focal action once the customer sends;
- three active or prepared Offers;
- a connected `Northline Studio Demo` Stripe App;
- a current catalog snapshot;
- a small `Local demo data` marker that does not compete with the action.

The owner inbox receives the primary Session through the Organisation summary
effect. Opening it switches to the strongly consistent Session query. The owner
room uses the same counter, accept, decline, Checkout, notification, and realtime
paths as production.

### First-run scenario

The separate first-run scenario starts with no Stripe history or Offers. Home
opens the normal non-dismissable required setup dialog:

1. choose test or live-shaped demo data;
2. press `Connect Stripe`;
3. see a local Stripe App authorization window with the requested permissions;
4. authorize `Northline Studio Demo`;
5. watch `Account -> Catalog -> First offer` progress;
6. land on Home with `Create your first offer` as the only primary action;
7. choose an imported Product and Price in the real five-stage Workbench;
8. activate and preview the Offer;
9. open Stripe Settings and run `Refresh catalog`.

The local authorization window should look intentionally like a simulator, not a
forged Stripe page. It explains that the deployed product opens Stripe and Nango
at this point.

## Local demo conductor

A thin local-only strip sits above the merchant page and makes the two-seat
journey explicit:

- `1 · Customer store · This tab`
- `2 · Open owner desk`
- `Reset customer`

The owner desk repeats the same two-tab map in its local-only sidebar. Judges
open the Customer store and Owner desk before starting and keep both tabs open
for the full haggle.

The active item and unread owner or mail count update quietly. The strip may be
sticky, but no negotiation call to action floats over merchant content.

`New customer run` clears only browser participant state and generates a fresh
demo contact alias. It does not rewrite event history. Restarting `npm run demo`
uses fresh temporary Worker storage and restores the complete deterministic seed.

The conductor is a local harness. It is not included in production bundles and
cannot be enabled with a query parameter, request header, or browser storage
value.

## External simulator surfaces

### Demo inbox

The notification workflow sends the real rendered owner and customer messages to
a local mail sink. The inbox shows:

- recipient and masked subject metadata;
- accepted or attention delivery state;
- the owner Clerk-protected deep link;
- the customer's one-time resume link;
- a `Delay next message` recovery control.

Opening the customer link uses the real GET confirmation and POST consumption
flow. Refreshing or reusing it demonstrates single-use rotation.

### Stripe App authorization

The local Nango and Stripe simulator implements only the endpoints Lets Haggle
uses. Its authorization page shows the requested permissions:

- account read;
- Product read;
- Price read;
- Checkout Session read and write.

Completing authorization emits the same signed lifecycle payload consumed by the
control plane. Account verification and catalog synchronization then use the same
Nango client and queue path as production.

### Checkout mirror

The local Checkout page is deliberately simple and Stripe-shaped without copying
Stripe branding. It displays the exact request captured by the simulator:

- merchant account;
- payment or subscription mode;
- every Product, unit amount, and quantity;
- total and currency;
- agreement ID, version, and terms hash;
- Checkout idempotency key fingerprint.

Its action says `Return to Northline Studio`. It does not collect card details and
cannot emit a completion webhook.

## Seeded world

### Ready organisation

```text
organisation_id: org_demo_northline
owner_user_id: user_demo_owner
owner_role: org:admin
display_name: Northline Studio
allowed_origin: http://localhost:8788
Stripe environment: sandbox-shaped local data
Stripe account: Northline Studio Demo
catalog: 5 Products, 7 eligible Prices
```

The catalog contains fixed one-time, monthly, and yearly Prices so the Offer
Workbench can demonstrate every supported cadence. The merchant page uses three
active one-time Offers. The owner library also contains one monthly draft to make
catalog filtering and recurring review visible.

### Prepared history

The ready organisation starts with two non-focal historical rows:

- one agreed Haggle with Checkout ready;
- one declined Haggle.

They make the inbox and filters legible before the live Session arrives. Neither
is waiting on the owner. The customer created during the judge path becomes the
only `Your turn` row.

### Seed rules

- Use stable semantic handles in the seed driver, but let the command boundary
  mint valid domain IDs where production does.
- Wait for each projection or integration result before issuing the dependent
  step.
- Seed Stripe state by completing the simulated authorization and catalog result
  flow, not by inserting a connection projection.
- Seed Offers through the same owner command envelopes used by the Workbench.
- Seed historical Sessions through the normal gateway and participant or owner
  commands.
- Report a clear startup failure if any expected projection does not become
  ready.

## Local architecture

```mermaid
flowchart LR
    J[Judge browser]
    STORE[Merchant page and demo conductor]
    WIDGET[Widget Worker]
    WEB[Astro owner desk]
    API[Control-plane Worker]
    ORG[Organisation DO]
    SESSION[HaggleSession DO]
    Q{{Local queues}}
    WF[Workflows Worker]
    AUTH[Demo auth service]
    EXT[Local integration simulator]

    J --> STORE
    STORE --> WIDGET
    J --> WEB
    WEB --> API
    WIDGET --> API
    API --> AUTH
    API --> ORG
    API --> SESSION
    ORG --> Q
    SESSION --> Q
    Q --> WF
    WF --> EXT
    EXT -->|signed Nango lifecycle| WEB
    WF -->|result commands| ORG
    WF -->|result commands| SESSION
    J --> EXT
```

### Real and simulated boundaries

| Capability                 | Local implementation                                      | Production implementation                        |
| -------------------------- | --------------------------------------------------------- | ------------------------------------------------ |
| Owner UI                   | Real Astro pages and islands                              | Same                                             |
| Owner identity             | Fixed demo principal from a local auth binding            | Clerk session and auth service                   |
| Commands and queries       | Real control-plane API                                    | Same                                             |
| Organisation state         | Real event-sourced Durable Object                         | Same                                             |
| Session state              | Real event-sourced Durable Object                         | Same                                             |
| Realtime                   | Real Organisation and Session WebSockets                  | Same                                             |
| Customer authorization     | Real grant and participant token after local verification | Real grant and participant token after Turnstile |
| Effects and queues         | Real process manager and local queues                     | Same                                             |
| Stripe credentials         | None                                                      | Nango                                            |
| Nango and Stripe responses | Contract-faithful local simulator                         | Nango proxy and merchant Stripe                  |
| Notifications              | Real workflow rendering to local inbox                    | Cloudflare Email                                 |
| Checkout                   | Captured request and local mirror                         | Stripe-hosted Checkout                           |

## Secretless identity and security

The demo uses a separate local composition root rather than a production
`DEMO_MODE` bypass:

- a demo Wrangler composition binds the control plane to a tiny local auth Worker;
- the local auth Worker accepts fixed non-secret bearers for the ready and
  first-run organisations and returns the matching demo owner context;
- the production auth service remains Clerk-only;
- the owner desk resolves identity through one server-side adapter, with Clerk and
  demo implementations selected by their build entry;
- browser API calls remain same-origin and the owner token is attached by the
  Astro server;
- the control plane still authenticates every owner command and query;
- the Widget Worker still exact-matches `http://localhost:8788`;
- the verification simulator returns structured Siteverify-shaped results and the
  public browser cannot submit a trusted boolean;
- demo bindings listen on loopback only and make no outbound network calls.

Production configs contain no demo auth binding, conductor, simulator, seed
endpoint, or scenario switch. A production deployment therefore cannot be placed
in demo mode through configuration drift.

## Startup and routes

`npm run demo` builds the affected bundles, starts the local composition, waits
for health checks, seeds the ready and first-run organisations, and prints:

```text
Lets Haggle local demo is ready

Merchant story   http://localhost:8788/
Owner desk       http://localhost:4321/
Demo inbox       http://localhost:8790/mail
First-run setup  http://localhost:8790/scenarios/setup

No secrets loaded. No external network required.
```

Suggested fixed ports:

| Service                         | Port |
| ------------------------------- | ---: |
| Owner desk                      | 4321 |
| Control plane                   | 8000 |
| Workflows                       | 8002 |
| Demo auth                       | 8003 |
| Merchant and Widget Worker      | 8788 |
| Integration simulator and inbox | 8790 |

If a port is unavailable, startup fails with the service name and port instead of
silently choosing another URL and invalidating the seeded origin.

## Feature coverage

| Feature                                 | Primary path              | Optional local surface               |
| --------------------------------------- | ------------------------- | ------------------------------------ |
| Merchant-owned inline entry             | Yes                       | Other two packages                   |
| Public offer and origin authorization   | Yes                       | Wrong-origin recovery case           |
| Turnstile boundary                      | Local contract equivalent | Replayed-token case                  |
| Scoped customer participant access      | Yes                       | Resume-token rotation                |
| Owner inbox and deep link               | Yes                       | Demo notification email              |
| Complete customer counter               | Yes                       | Policy rejection                     |
| Complete owner counter                  | Yes                       | Accept or decline alternatives       |
| Immutable proposal ledger               | Yes                       | Historical Sessions                  |
| Realtime and reconnect                  | Yes                       | Forced disconnect control            |
| Exact agreement                         | Yes                       | Merchant-managed handoff             |
| Stripe Checkout preparation             | Yes                       | Attention and regeneration           |
| Stripe App connection                   | Seeded result             | Full first-run scenario              |
| Product and Price import                | Seeded result             | Refresh catalog                      |
| Offer creation and activation           | Prepared Offers           | Full Workbench scenario              |
| One-time, monthly, yearly catalog rules | One-time story            | Draft Offer tour and automated smoke |
| Customer resume email                   | Background proof          | Demo inbox                           |
| Owner notification failure              | No                        | Recovery lab                         |
| Merchant agreement API                  | Automated proof           | Agreement inspector                  |

## Relationship to the live deployment

The local and live demonstrations tell the same story:

| Local                          | Live                             |
| ------------------------------ | -------------------------------- |
| Demo owner principal           | Real Clerk user and organisation |
| Local verification service     | Cloudflare Turnstile Siteverify  |
| Local Stripe App authorization | Stripe App OAuth through Nango   |
| Local catalog fixtures         | Merchant Products and Prices     |
| Local mail sink                | Transactional email provider     |
| Local Checkout mirror          | Merchant Stripe-hosted Checkout  |

UI components, command envelopes, aggregate decisions, projections, effects,
queue jobs, and role-safe views do not fork. A feature is not considered complete
if it works only in the simulator.

The live merchant page may add a QR code or `Try this live` link when a
`DEMO_LIVE_URL` is supplied. The element is absent when no live URL is configured,
so local startup still needs no environment variables.

## Implementation slices

### Slice 1: local composition

- Replace the root `demo` script with a multi-service demo runner.
- Add loopback-only demo Wrangler configurations and health checks.
- Add the fixed demo auth binding without changing the Clerk auth service.
- Add a server-side owner-session abstraction so production uses Clerk and the
  demo build uses the local principal.
- Render local account chrome in `AppShell` without Clerk client components.

Exit when Home, Offers, Haggles, and Settings load locally with no credentials and
the control plane still authorizes every request as `org_demo_northline`.

### Slice 2: integration simulator and seed

- Add contract-faithful Nango connect, proxy, account, Product, Price, and Checkout
  responses.
- Add the Siteverify response and local notification sink.
- Route Workflows outbound transports to simulator service bindings in the demo
  composition.
- Add the command-driven deterministic seed and startup readiness barrier.
- Keep all demo storage in a new temporary directory per run.

Exit when the ready organisation is produced entirely through commands, effects,
queues, and integration-result commands without network access.

### Slice 3: merchant page and headless embed

- Replace the current single-package hint page with the Northline package
  selector and selected manifest.
- Add a no-launcher embed API and wire the inline `Haggle with me` button.
- Remove the in-memory Session map, fixed automatic owner reply, and static
  Checkout redirect from the current demo server.
- Preserve responsive, keyboard, reduced-motion, and screen-reader behavior.

Exit when the merchant page has no floating launcher and opens the real customer
widget for the selected active Offer.

### Slice 4: two-party judge path

- Add local conductor links and unread state.
- Ensure a customer counter appears in Home and Haggles through the real summary
  projection.
- Exercise owner Session commands and both realtime sockets.
- Return simulated Checkout through the real commerce queue.
- Add exact agreement inspection to the Checkout mirror.

Exit when two browser tabs complete the primary path twice without a refresh or
manual data repair.

### Slice 5: onboarding and recovery

- Add the first-run organisation and Stripe authorization simulator page.
- Exercise automatic import, catalog refresh, Offer Workbench creation, and
  activation.
- Add the local inbox, resume flow, delayed notification, forced socket
  disconnect, Checkout attention, and regeneration controls.
- Make scenario controls unavailable outside the local composition.

Exit when every optional feature row above has a deterministic rehearsal path.

### Slice 6: judge polish and verification

- Add startup diagnostics and a concise printed runbook.
- Time the primary path with someone who has not seen the product.
- Run clean desktop, mobile, keyboard, dark, and reduced-motion passes.
- Assert that the complete demo makes no external requests.
- Record screenshots and exact verification commands.
- Update `MVP_PLAN.md` and `BUILD_WEEK_PROGRESS.md` only after each slice passes.

Exit when a clean checkout of the repository can run the path with only the
documented Node, npm, Rust, and Wrangler toolchain.

## Acceptance gates

The full local demo is ready only when:

- one command starts every required service and reports readiness;
- removing all relevant environment variables does not change startup;
- the merchant page shows pricing options and an inline `Haggle with me` action;
- no built-in floating launcher exists in the DOM;
- the owner desk opens without sign-up and visibly identifies local demo data;
- customer and owner views are real product components backed by the same Session;
- both views update through WebSockets;
- refreshing either view preserves the committed proposal;
- a customer cannot issue an owner command and the demo owner cannot cross into
  another organisation;
- the agreement is immutable and its total matches the final proposal;
- the captured Checkout request matches the agreement line by line;
- duplicate queue delivery returns one logical Checkout;
- returning from Checkout creates no paid state;
- the first-run Stripe flow and explicit catalog refresh both work;
- the demo inbox can consume a resume link once and rejects reuse;
- restarting the command restores a clean deterministic environment;
- no request leaves localhost during the full rehearsal;
- the primary path completes twice in a row in under three and a half minutes.

## Deliberate cuts

Do not spend judge time on:

- entering real card data;
- a fake payment-success celebration;
- configuring email or Clerk;
- exposing internal event streams as a product feature;
- a free-form chat transcript;
- showing every Offer Workbench field in the primary path;
- an owner setup wizard before the customer story;
- preserving the old in-memory demo as a second supported path.

The demo should make the real architecture visible through reliability, exact
state, and synchronized screens rather than through developer diagnostics.
