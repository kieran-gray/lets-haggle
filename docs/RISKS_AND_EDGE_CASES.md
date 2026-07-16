# Risks and edge cases

## Risk register

| Severity | Risk                                              | Consequence                                                | Required mitigation                                                                                      |
| -------- | ------------------------------------------------- | ---------------------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| Critical | Submitted email is treated as verified identity   | Owner attributes a negotiation to the wrong person         | Separate random participant token; label the contact address as customer supplied and unverified         |
| Critical | `offer_id` or `session_id` is treated as a secret | Anyone with source or URL can access or act                | Separate customer token and Clerk owner authorization                                                    |
| Critical | Client controls price or Stripe references        | Underpayment or wrong merchant charge                      | Build Checkout only from frozen server agreement                                                         |
| Critical | Acceptance races with a counteroffer              | Parties believe different terms won                        | One Session DO, immutable proposal versions, optimistic session version                                  |
| Critical | Wrong Stripe Connect charge model                 | Incorrect merchant of record, fees, refunds, or liability  | Approve direct-charge model with payment and legal review                                                |
| Critical | Payment redirect is treated as proof              | Unpaid customer receives service                           | Verified, idempotent Connect webhook is authoritative                                                    |
| Critical | Merchant cannot provision negotiated terms        | Customer pays for a package the app cannot enforce         | Signed deal-manifest webhook and merchant integration contract                                           |
| Critical | Hidden personal profiling sets floors             | Trust damage, discrimination, regulatory exposure          | One consistent offer policy, no behavioural willingness-to-pay data                                      |
| Critical | Projector or request handler performs an effect   | Lost, duplicated, or untracked email and payment work      | Domain event to persisted process-manager effect to queue to resolved result command                     |
| High     | Public widget becomes an email bomb               | Reputation and deliverability damage                       | Origin grant, Turnstile, resume-send cooldowns, email and offer budgets                                  |
| High     | Offer changes race with session creation          | Session starts from terms the owner just paused or changed | Organisation DO serializes `RequestHaggleSession` with changes and records the exact snapshot atomically |
| High     | Effect rereads a projection changed by its event  | Email, Checkout, or Session DO uses mismatched state       | Put the complete required snapshot into the event and effect payload                                     |
| High     | Connect webhook cannot route its account ID       | Account or catalog state stops updating                    | Strong Stripe route registry, retry when mapping is not yet available                                    |
| High     | Stripe catalog changes mid-session                | Checkout mismatch or unavailable item                      | Freeze display snapshot, revalidate integration, owner attention state                                   |
| High     | Owner is offline                                  | Customer abandons or feels ignored                         | Baseline can be accepted, async session, response expectation, reminders                                 |
| High     | Connected account disconnects                     | Checkout cannot complete                                   | Suspend offer, preserve session, repair and retry without changing agreement                             |
| High     | Taxes or unavoidable fees appear late             | Customer harm and consumer-law exposure                    | Display complete total and tax treatment before acceptance                                               |
| High     | Notification delivers PII to wrong channel        | Privacy incident                                           | Verified destinations, minimal notification content, preference controls                                 |
| High     | Free-form content enables XSS or harassment       | Account compromise or abuse workload                       | Plain text only, escaping, limits, report and block controls                                             |
| High     | Queue or webhook duplicates work                  | Duplicate Checkout, email, or fulfillment                  | Stable idempotency keys and effect/event ledgers                                                         |
| Medium   | CSP or content blocker breaks embed               | Lost conversion                                            | Document directives and offer first-party fallback                                                       |
| Medium   | Third-party cookies unavailable                   | Customer cannot resume                                     | Scoped bearer token in isolated iframe, not cookie-dependent                                             |
| Medium   | Customer probes price floor                       | Commercial policy leakage                                  | Neutral rejection, dedup limits, accept that determined probing remains possible                         |
| Medium   | Creator leaves the company                        | Offers become orphaned                                     | Suspend via Clerk webhook and add audited recovery or transfer policy later                              |
| Medium   | Currency formatting differs from arithmetic       | Incorrect perceived total                                  | Integer minor units, currency exponent library, server totals                                            |
| Medium   | Long session outlives terms                       | Stale commercial promise                                   | Quote and session expiry with explicit re-agreement                                                      |
| Medium   | Customer shares Checkout URL                      | Another person pays                                        | One active Checkout; merchant accepts that payer and session participant may differ                      |

## Identity and access edge cases

### Customer types someone else's email

The session is active because the participant credential, not the address,
authorizes the customer. The owner sees only a masked address labelled `Customer
supplied, not verified` and must not infer legal or company identity from it. The
uninvolved recipient may receive a transactional resume email, so rate limits,
global send budgets, an `I did not request this` path, and suppression of repeated
unwanted messages are required.

### Resume email is forwarded

The holder of the link can resume the customer role because the link is a bearer
credential. It proves possession of the link, not who created the session or legal
identity. Consuming it rotates the participant token version. For high-value deals,
add merchant-defined identity or company-domain checks outside the first release.

### Link scanner consumes a magic link

Corporate email security tools may prefetch links. Do not consume the resume token
on a bare GET. The GET renders a confirmation page and the browser performs a
same-site POST with a nonce, or use scanner-resistant token exchange behavior.

### Customer changes device

The one-time email link opens a first-party resume page and issues a new scoped
participant token after confirmation. Existing tokens may remain valid until
expiry or be rotated explicitly.

### Owner signs into the wrong Clerk organization

Return not found rather than leaking that the session exists. Offer creator user ID
and Clerk organization must both match.

### Owner is removed from the organization

Clerk webhook pauses active offers. Existing sessions become owner-unavailable
until an audited recovery policy resolves them. Do not silently grant another org
admin access.

## Offer and catalog edge cases

- Empty allowed-origin list: offer cannot activate.
- Duplicate or differently cased origins: canonicalize and show one entry.
- Localhost in live config: reject.
- Product deleted before it ever had a Price: remove from drafts and flag active
  offers.
- Product or Price archived: flag affected offers and block new agreements if
  Checkout cannot lawfully reproduce the terms.
- Product renamed: live sessions preserve the display snapshot they negotiated.
- Negotiation rule changed: new sessions use the new config version; active
  sessions do not.
- Required item removed by customer: domain rejects the proposal.
- Dependent item remains after its parent is removed: domain rejects with a public
  dependency reason.
- All items removed: reject unless an explicit free package is configured.
- Currency changes: require a new offer version and new session.
- Quantity multiplication overflows: checked integer arithmetic and bounded input.
- Currency with zero or three decimal places: currency-aware exponent handling,
  never assume two decimals.
- Owner sets a floor above baseline or maximum below minimum: activation validation
  fails.
- Baseline is outside policy: activation validation fails.

## Turn and agreement edge cases

- Two tabs send the same counter: command idempotency returns one proposal.
- Two different counters from the same version: one wins; the other refreshes.
- Recipient accepts a stale notification link: route loads current state and cannot
  accept the old proposal silently.
- Owner closes while customer accepts: serialized command order decides and both
  clients receive the resulting state.
- Customer submits after session expiry: command rejects and offers to start a new
  session from the current strongly read base offer.
- Server clock differs from client: server timestamps and deadlines win.
- WebSocket disconnects after commit before response: reconnect snapshot and
  command idempotency recover the result.
- Proposal note is offensive: owner can decline and report; notes are plain text and
  retained under a defined moderation policy.
- Party regrets an agreed deal before payment: there is no silent unaccept. The
  owner may cancel Checkout and close with an auditable reason, subject to contract
  terms.
- Config has a pre-authorized baseline: clearly label that the owner already accepts
  it.

## Checkout and payment edge cases

- Second acceptance commits but queue is delayed: show `Preparing secure checkout`
  and keep retrying from the durable outbox.
- Stripe POST times out: retry identical parameters and idempotency key.
- Stripe returns a saved 500 for an idempotency key: mark attempt attention-needed
  and create a new attempt only after reconciliation proves no Session exists.
- Checkout Session is created but callback to the Session DO fails: queue retries
  and records the same Stripe Session.
- Customer opens Checkout twice: both buttons resolve one active Session; Stripe
  receives the same Checkout URL.
- Checkout expires before payment: regenerate only if the quote is still valid.
- Customer returns through a success URL: treat it as navigation only and retain
  the handed-off agreement state.
- Merchant payment webhook is delayed or unavailable: the merchant resolves it in
  its payment system; Lets Haggle state does not change.
- Subscription is later canceled or unpaid: the merchant owns that lifecycle and
  the original Lets Haggle agreement remains immutable.
- Refund or dispute: the merchant handles it without rewriting the agreement.
- Agreement API credential is missing, wrong, or belongs to another organisation:
  return no manifest and use the same response as an unknown agreement.
- Stripe Customer email differs from the customer-supplied contact address: record
  both purposes without merging identities automatically.
- Connected account and offer environment differ: hard reject before Stripe.
- Unsupported mixed billing cadence: activation validation prevents the basket.
- Automatic tax cannot be enabled for the account: prevent activation when the
  merchant's tax policy requires it.

## Embed and browser edge cases

- Host page has a very high z-index: provide a documented container option and
  first-party fallback.
- Host transforms an ancestor and breaks `position: fixed`: attach at document root
  and test; fallback opens a top-level page.
- Mobile virtual keyboard covers controls: use dynamic viewport units, safe areas,
  and scroll the focused control into view.
- Page navigation leaves an orphaned iframe: loader cleans up and aborts inflight
  work.
- Script included twice: one registry deduplicates by offer and mount target.
- Multiple offers on one page: explicit handles, unique accessible labels, one open
  dialog at a time by default.
- `postMessage` arrives before iframe ready: nonce-bound ready handshake and bounded
  retry.
- CSP blocks loader, iframe, or Turnstile: diagnostic event and first-party link.
- JavaScript disabled: merchant may include a normal first-party haggle link.
- Screen reader does not announce iframe context: meaningful iframe title and
  dialog label.
- Reduced-motion setting: no tray-slide or celebratory motion.

## Notification edge cases

- Owner has no verified destination: dashboard realtime and inbox still work;
  activating the offer warns that external notification is unavailable.
- Email provider accepts then delays: show delivery as queued, not guaranteed read.
- Multiple changes happen quickly: notify only the latest proposal version.
- Owner has the dashboard open: in-app update may suppress duplicate email for a
  short configurable window, but never lose the durable inbox entry.
- Quiet hours: delay reminders, not the initial high-priority session notification
  unless the owner opts in.
- Notification link is forwarded: Clerk authorization still blocks the recipient.
- Customer unsubscribes from marketing: transactional session notifications remain
  separately controlled under the applicable legal basis and preferences.

## Legal and trust edge cases

- Consumer versus business customer: collect account type only where needed and do
  not assume an email domain proves business status.
- Personalized automated price: disclose where required, but the recommended first
  release does not perform behavioural price personalization.
- Human owner uses protected information from a note: minimize collected data,
  prohibit discriminatory decisions in terms, and provide reporting and audit.
- Total price depends on tax location not yet known: say what is included and obtain
  the information early enough to display the complete payable total before final
  acceptance or require a second confirmation.
- Subscription renewal and cancellation terms: show in the agreement, not only in
  linked terms.
- Merchant changes terms page later: agreement stores a version and immutable copy
  or content hash.
- Customer requests deletion during a dispute: apply the documented legal hold only
  to necessary records and delete unrelated data.

This checklist is a design input, not legal advice. Launch jurisdictions require
qualified review of consumer, contract, equality, tax, privacy, electronic
marketing, and payments obligations.
