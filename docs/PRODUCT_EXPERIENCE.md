# Product experience

## How customers may feel

Lets Haggle can create a real customer win when it lets someone remove unwanted
features, cap risk, and shape a plan around how they work. It can also feel like a
trap if the customer suspects the public price is fictional, the merchant knows
their private willingness to pay, or confident negotiators receive better treatment.

Research on participative pricing suggests that more control can improve purchase
intent for some customers, while the effort and social discomfort of setting a
price can deter others. A 2022 set of experiments comparing pay-what-you-want,
pick-your-price, and fixed pricing found meaningful differences based on how much
cognitive effort customers prefer. See
[Rathore et al., Journal of Business Research](https://doi.org/10.1016/j.jbusres.2021.12.001).

Research on personalized prices is a stronger warning. Experiments have found
negative fairness reactions even among some customers who benefit, with fairness
mediating trust and purchase response. See
[Hufnagel, Schwaiger, and Weritz](https://doi.org/10.1016/j.jbusres.2021.10.002)
and [Priester, Robbert, and Roth](https://doi.org/10.1057/s41272-019-00224-3).

The product should therefore optimize for agency and legibility, not maximum
consumer-surplus extraction.

## Experience principles

1. **A fixed-price path always exists.** The customer can accept the active
   baseline without negotiating.
2. **The package changes for a visible reason.** Products, quantities, limits, and
   support terms explain the total. No unexplained personal score changes a price.
3. **Sending is accepting.** Every action has plain commercial meaning.
4. **No surprise bill.** Show one-time cost, recurring cost, interval, included
   usage, overage terms, tax treatment, and cancellation terms before acceptance.
5. **Asynchronous by design.** State whose turn it is and when a reply is expected.
   Never force both people to remain online.
6. **No negotiation theatre.** Do not fake owner presence, competing customers,
   scarcity, or "AI thinking."
7. **No casino pressure.** No countdown timer, flashing price, confetti loop,
   streak, loot-box animation, loss framing, or red urgency pulse.
8. **Equal rules.** The same offer policy applies to every customer. Do not use
   behavioural data to change floors.
9. **A clean exit.** Either party can decline. The customer can request data
   deletion and opt out of unrelated marketing.
10. **Agreement has a receipt.** Both parties can inspect the exact agreed manifest
    and its status after Checkout.

## Design direction

### Domain

- a trading table
- two offer trays
- product tiles and quantities
- a turn token
- a proposal ledger
- locked and negotiable terms
- a handshake receipt
- a sealed deal manifest

### Color world

- charcoal trading-table surface
- soft black ink
- warm paper for deal summaries
- muted brass for negotiable values
- mineral blue for the customer's side
- deep green for mutual agreement
- restrained rust for destructive or expired states

### Signature

The signature element is a mirrored two-sided offer table that converges into a
single central deal strip. The left and right sides show who proposed what; the
center always shows the one current offer, whose turn it is, and the precise path
to agreement. On mobile, the two trays stack but the central deal strip remains
sticky.

This is recognizably a trade without looking like a stock terminal or casino.

### Defaults to reject

- Generic chat window: use proposal cards with an optional short note instead.
- Three-column SaaS pricing table: use a bilateral offer workspace and item ledger.
- Dense stock-trading terminal: use restrained financial precision with generous
  review space.
- Game inventory full of glowing rarity colors: use one accent per role and color
  only for meaning.
- Wizard with hidden totals until the last step: keep totals and cadence visible at
  every turn.

### Direction

The interface should feel like a calm, premium trading table: tactile enough to
make exchanging items understandable, serious enough for a recurring commercial
commitment. Use borders and subtle surface shifts rather than heavy shadows. Use a
4px spacing base, tabular numerals for money, and a compact 1.2 type scale in the
active negotiation area. The final review becomes more spacious and document-like.

## Customer journey

### 1. Launcher

Support two installation modes:

- Lets Haggle renders an accessible button with merchant-configured label.
- The merchant renders their own button and calls the public `open()` API.

Recommended labels to test:

- Build your plan
- Shape this package
- Discuss this price
- Lets Haggle

"Get a secret price" and "See how low we'll go" should not be allowed defaults.

### 2. Email entry

Before the field, say why the email is needed:

> We use your email to send session updates and a secure return link. It does not
> subscribe you to marketing.

Show that an email link is coming before submission. Load Turnstile only on the
submission path. After submission, keep the active session in the dialog and let
the customer begin immediately. Explain that the email is customer supplied and
is used for transactional updates and a secure return link, not as a verified
identity. Let the customer request another resume link after a visible cooldown
and say when the owner has been notified.

### 3. Initial offer

The configured baseline is already a valid owner proposal. The customer sees:

- merchant identity
- products and plain-language value
- required and optional items
- quantities and included usage
- one-time and recurring totals
- billing interval
- tax treatment
- which values can be changed
- "Accept this package" and "Make a counteroffer"

This makes the owner being offline harmless for a customer who likes the baseline.

### 4. Counteroffer

Only negotiable controls become editable. The customer sees the effect on totals
immediately. Changes appear as a concise diff from the prior offer:

```text
Removed: Advanced analytics
Changed: 10 seats to 6
Changed: £99/month to £79/month
Recurring total: £149/month to £89/month
```

The primary action is "Send and accept this offer." That copy makes the protocol
clear. A short optional note supports context without turning the product into a
moderation-heavy chat app.

### 5. Waiting

Show:

- whose turn it is
- when the proposal was sent
- the merchant's stated response window
- notification status
- a copy of the current proposal
- close and return-later actions

Do not use a ticking countdown. If the session expires, show an absolute date and
send a reminder before it happens.

### 6. Acceptance and Checkout

The recipient reviews a non-editable deal manifest. The action says "Accept this
offer." After acceptance, show "Preparing secure checkout" while the queue-backed
Stripe operation runs. Once ready, the customer deliberately opens Stripe-hosted
Checkout in a top-level page or new tab. Do not embed Stripe Checkout inside the
haggle iframe.

Checkout is the handoff boundary. The customer continues through the merchant's
Stripe-hosted flow and returns to a merchant-configured route. Lets Haggle may show
that Checkout is ready or has been opened, but never claims payment processing or
payment success.

Merchants that do not want Lets Haggle to create Checkout use the same immutable
agreement through the authenticated server-to-server endpoint.

## Owner journey

### Offer setup

The focal task is building one safe negotiation policy, not styling a widget.
Creating or selecting an organisation opens Home. Before any other product
screen, a required full-page dialog connects either the merchant's sandbox or
live Stripe catalog and carries account verification through the automatic first
import. This is the normal product path used by both demonstrations and production
organisations.

The dialog releases after importing an active fixed one-time, monthly, or yearly
Price. That completion is remembered by durable projected history. Later
authorization trouble appears as an attention state on Home and in Settings, but
never blocks access to existing Offers or Haggles.

Organize setup in this order:

1. connect Stripe
2. choose the first Product and Price, deriving Offer identity, currency, cadence,
   and amount
3. add any compatible catalog items and confirm the baseline basket
4. define what the customer can change
5. define internal limits and item dependencies
6. set response expectations and notifications
7. set allowed origins
8. preview customer and owner views
9. activate, verify the projected public view, and test strong session authorization

Keep hidden floors visually separate from customer-visible configuration. Include
a test matrix that demonstrates the lowest and highest possible basket before
activation.

### Incoming proposal

Session initialization appears in the owner inbox without sending an email while
the customer has the turn. After a customer counter, the owner notification opens
a Clerk-protected route. The owner sees the proposal diff first, then the whole
basket and history. The two useful actions dominate:

- Accept this offer
- Make a counteroffer

"Decline" is available but quieter. Stripe, customer identity, audit, and policy
details are secondary panels.

### Session inbox

Prioritize by actionability:

- your turn
- Checkout needs attention
- awaiting customer
- Checkout ready
- closed

Do not copy a generic CRM table. Use a proposal-led inbox with current total,
delta, age, and owner action as the primary row values.

## Accessibility and embed behavior

- Use native button and dialog semantics around the iframe host.
- Move focus into the dialog on open and return it to the launcher on close.
- Escape closes unless a destructive confirmation is active.
- Trap focus correctly, lock background scroll, and mark background content inert
  where browser support permits.
- Use a full-screen sheet on small mobile viewports.
- Never rely on red and green alone for parties or status.
- Support 200 percent zoom, keyboard-only operation, screen readers, reduced
  motion, high contrast, and long localized currency strings.
- Announce turn and proposal updates through a restrained live region.
- Use locale-aware currency display but store integer amounts and currency codes.
- Make product reordering meaningful in reading order, not merely visual order.
- Offer a first-party fallback when iframe, CSP, Turnstile, or content blockers
  prevent the embed from working.

## Copy and trust rules

- Call a human a person or owner, never an algorithm.
- If automatic policy accepts an offer, label it as a pre-approved rule.
- Explain what changes and why.
- State whether the final price is recurring.
- Keep "save" language factual and based on the active baseline.
- Never say "best price" unless the merchant can substantiate it.
- Never say "only for you" merely because the deal has a session ID.
- Keep legal terms reachable before the acceptance action.

## Research and regulatory guardrails

EU consumer information rules require disclosure when a price is personalized by
automated decision-making and profiling. See the
[European Commission consumer pricing guidance](https://europa.eu/youreurope/citizens/consumers/unfair-treatment/unfair-pricing/index_en.htm).
UK guidance requires total, unavoidable charges to be clear and timely. US
regulators have also examined "surveillance pricing" that uses granular personal
behaviour to set individualized prices. See the
[FTC's 2025 staff findings](https://search.ftc.gov/news-events/news/press-releases/2025/01/ftc-surveillance-pricing-study-indicates-wide-range-personal-data-used-set-individualized-consumer).

The simplest product and legal posture is to avoid behavioural price profiling
entirely. A human-visible, itemized negotiation under one consistent offer policy
is easier to explain and more likely to feel fair. This is a product recommendation,
not legal advice.
