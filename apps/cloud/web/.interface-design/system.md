# Lets Haggle interface system

## Direction

Lets Haggle is a calm, premium trading table for preparing and exchanging exact
commercial proposals. It should feel tactile enough to make package changes
obvious and serious enough for a recurring agreement. The owner is usually a
time-poor merchant who needs to publish a safe offer or answer a customer without
learning the underlying event, Stripe, or projection model.

Primary navigation contains `Home`, `Haggles`, and `Offers`. Organisation-wide
Stripe maintenance controls live in the bottom Settings menu. Install,
appearance, terms, and offer-specific payment choices stay in the context of an
offer.

## Domain and signature

- Domain: offer trays, package composition, negotiable terms, private limits,
  turn-taking, proposal ledger, sealed agreement, secure payment handoff.
- Color world: warm paper, graphite ink, mineral blue, muted brass, bottle green,
  kiln rust, and fog grey.
- Signature: the Deal Spine. It consistently shows the current package total,
  what can move, whose action is next, and the path to agreement.
- Reject generic configuration dashboards, CRM tables, chat transcripts, pricing
  cards, raw integration fields, and stock-terminal density.

## Hierarchy

- One decision or action dominates each view.
- Offers use a five-stage flow: Product, Offer details, Flexibility, Customer
  access, Review.
- First run lands on Home and uses a non-dismissable required Stripe dialog until
  the organisation imports one active fixed one-time, monthly, or yearly Price.
  New Offers require one active connection with an imported catalog and bind it
  automatically.
- New offers progress sequentially and cannot leave Product without a usable
  package. Existing offers open on Review and allow direct navigation to any
  stage.
- The active step uses weight, contrast, and space. Completed steps remain quiet.
- Money is always tabular and visually stronger than metadata.
- Haggles order information by actionability: current change, current total,
  required action, then history and technical detail.
- Type scale uses a compact 1.2 ratio: 11px metadata, 14px body, 17px section,
  20px page subsection, 24px page heading.

## Palette and semantics

All implementation colors bind to DaisyUI semantic tokens from `global.css`.

- `base-100`: warm paper surface and immutable summaries.
- `base-200`: canvas and inset editable controls.
- `base-300`: quiet boundaries.
- `base-content`: graphite ink.
- `primary`: mineral blue for current action, selection, and focus.
- `secondary` / `warning`: muted brass for negotiability, private limits, and
  commercial attention.
- `success`: active offers and sealed agreements only.
- `error`: destructive actions and real blockers only.

Color communicates state. It is never decorative.

## Depth and surfaces

- Depth strategy: borders plus subtle surface-color shifts. No floating card
  shadows.
- Canvas and sidebar share the same temperature; a quiet border separates them.
- Inputs use an inset `base-200` treatment.
- Popovers and menus use `base-100` above their parent with a quiet border.
- Immutable proposals and review manifests use warm paper surfaces.
- Radius is a crisp 4px across fields, controls, and panels.

## Typography

- IBM Plex Sans: headings, labels, buttons, instructions, and ordinary UI copy.
- JetBrains Mono: money, versions, identifiers, timestamps, Deal Spine labels,
  and compact instrumentation.
- Hierarchy uses weight and text tone before increasing size.
- Headings use tight tracking and balanced wrapping. Body copy uses readable line
  height and pretty wrapping.

## Spacing and density

- Base unit: 4px.
- Micro gaps: 4px and 8px.
- Control padding: 8px vertical, 12px horizontal.
- Panel padding: 16px compact, 24px focal or document-like.
- Section gaps: 24px; major flow gaps: 32px.
- Interactive hit areas are at least 44px even when the visible icon is smaller.

## Reusable patterns

- Primary button: 36px minimum height, 12px horizontal padding, 4px radius,
  14px/600. Use one per view.
- Sticky mobile action bar: warm paper surface, quiet top border, 12px padding,
  safe-area-aware bottom padding.
- Stage rail: 208px desktop width; numbered 32px marker; active stage uses primary
  ink and a primary marker; completed stages use a check; mobile uses `Step n of 5`.
- Focal form panel: maximum 720px reading width, `base-100`, quiet border, 24px
  desktop padding and 16px mobile padding.
- Package row: name leads, required/optional is tertiary, quantity and money use
  mono tabular numerals, edit is a quiet button.
- Information button: native button, 44px hit area, 18px visible circle, click and
  keyboard toggled popover, Escape dismissal, `aria-expanded` and `aria-controls`.
- Field error: placed directly beneath the affected control; error color plus
  text, never color alone.
- Offer list row: next action and commercial total lead; version and technical
  metadata stay hidden from the default view.
- Stripe Settings: one organisation-wide surface for connect, reconnect, catalog
  refresh, and disconnect. Its readiness chain is `Account → Catalog → Offers`.
- Required Stripe setup: full-page native dialog on Home, one focal action per
  state, explicit test or live catalog choice, inline OAuth and import progress,
  and `Account → Catalog → First offer` rail. First successful import releases it
  permanently; later connection attention never blocks existing work.
- First-run Stripe gate: if no usable imported catalog exists, creating an Offer
  becomes a focused setup handoff to Settings rather than rendering a disabled
  form.
- Imported Stripe selection: the active connection is automatic. Product begins
  with one combined Product and Price choice across every supported active fixed
  Price. The first choice derives the Offer name when blank, currency, cadence,
  imported item, and immutable amount in one update. Additional Products are
  filtered to the established currency and cadence. Offer details treats Stripe
  billing fields as read-only source data and sends changes back to Product.
- Merchant-managed handoff remains a quiet secondary path from Product and Offer
  details. It keeps the imported commercial description as an editable starting
  point while removing Stripe catalog references.
- Deal Spine: dark graphite strip, warm-paper text, exact total in mono, and a
  compact statement of what can move or whose turn is next.

## Copy and help

- Use owner language: `Save changes`, `Activate offer`, `Pause offer`, `Current
offer`, `Customer can change`.
- Avoid `commit`, `ledger`, `workbench`, `projection`, `strong public version`,
  and raw identifiers in primary UI.
- Obvious fields receive no help text.
- Required guidance and validation remain inline.
- Helpful but optional context belongs behind an accessible information button.
- Customer-facing copy avoids em and en dashes and never claims payment state.

## States and motion

- Every control includes default, hover, active, focus, and disabled states.
- Lists and flows include loading, empty, error, filtered-empty, saving, and stale
  states.
- Motion is limited to opacity and transform, under 250ms, with custom ease-out.
- Reduced-motion mode removes movement while retaining state changes.
