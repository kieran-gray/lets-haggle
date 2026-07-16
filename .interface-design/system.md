# Lets Haggle Interface System

Design decisions for the owner app in `apps/cloud/web` and the customer surface
in `apps/cloud/widget`. Both use JetBrains Mono and share one negotiation-table
visual language.

## Direction and feel

Lets Haggle is a calm commercial negotiation desk. It should feel closer to a
proposal ledger and a trading table than a CRM, chat app, or analytics dashboard.
The focal point is always the next commercial decision and the exact whole
proposal currently on each side.

Use language from the domain: baseline, proposal, turn, agreement, offer version,
owner, and customer. Do not present negotiation as free-form chat. Do not use
generic stat-card dashboards or stock-terminal density.

## Tokens and color

- Two themes only: `lets-haggle` and `lets-haggle-dark`, toggled with
  `data-theme` and stored under `lh-theme`.
- The light theme uses warm paper surfaces, soft ink, mineral blue, muted brass,
  bottle green, and kiln rust. The dark theme uses charcoal and warmer muted
  versions of the same accents.
- Product components use DaisyUI semantic tokens. Do not hardcode hex values
  outside the theme definitions or standalone brand artwork.
- Mineral blue identifies the owner baseline. Muted brass identifies the
  customer side. Green is reserved for ready, accepted, or paid states. Rust is
  reserved for states requiring intervention.

## Depth, spacing, and type

- Use borders and subtle surface shifts for depth. Floating customer dialogs may
  use one broad shadow against the backdrop.
- Use a 0.25rem base radius. Controls and product surfaces should remain crisp.
- JetBrains Mono is the product face. Use uppercase tracked micro-labels at
  10px or 11px. Use tabular numerals for every price, quantity, and version.
- Work on the 4px spacing grid. Prefer quiet space around one strong surface to
  grids of small cards.
- Keep primary text near full contrast, secondary text around 60 percent, and
  labels around 45 percent.

## Signature component: Deal Spine

The Deal Spine is the defining interface element. Two mirrored offer trays meet
at a high-contrast central line with a restrained exchange mark. The left tray is
the owner baseline; the right tray is the customer's current proposal or allowed
range.

Each tray shows the same line-item structure, aligned totals, and short term
details. A proposal crosses the spine as one version. Acceptance seals one exact
version. On narrow screens the vertical spine becomes horizontal between stacked
trays.

The shared dashboard implementation lives in
`apps/cloud/web/src/components/haggle/DealSpine.astro`. The widget start state
uses the same composition inside its Shadow DOM styles.

## Shell and routes

- Primary navigation contains Haggles, Offers, Catalog, and Settings only.
- Install belongs inside an offer and never becomes a primary navigation item.
- Haggles is the owner inbox and default signed-in destination.
- Preserve Clerk organization switching and the owner account boundary without
  bringing workspace or RAG terminology into the primary experience.
- Normal initial states should sound ready and calm. Do not frame them as errors,
  failures, or empty states.

## Conventions

- Customer-facing copy is direct, vendor-agnostic, and free of em or en dashes.
- Preview values must be labelled as previews or draft structure until backed by
  a real query.
- Use the existing Astro island system. Interactive pages get one root read model
  and one query per island.
- Gate cloud-web changes with Astro typecheck and tests. Gate widget changes with
  typecheck, tests, and its split-bundle build.

## Retained marketing site

- Keep the marketing site editorial and personal, led by Fraunces display type,
  warm paper, soft ink, muted plum, and brass details.
- Use crisp borders and ruled sections instead of generic rounded marketing
  cards or decorative gradients.
- Keep founder material brief on the homepage. Use a thin dark text banner just
  above the final call to action, linking to a dedicated About page.
- Keep personal photography on the About page rather than in the main homepage
  flow.
- Shared marketing shell elements belong in focused components. New sections
  should be separated into their own files whenever practical.
