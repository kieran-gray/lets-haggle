# Security and abuse

## Security properties

The first release should be able to state all of these precisely:

1. A public `offer_id` identifies configuration but authorizes nothing.
2. Only an allowed browser origin can obtain an embed bootstrap grant.
3. Turnstile is validated server-side and reduces automated abuse, but does not
   prove identity.
4. The customer contact email is unverified in the MVP and is never treated as
   identity. Customer authorization comes from a random, session-scoped
   participant credential issued after the gated session request.
5. Only the Clerk user who created the offer can act as the owner.
6. Every accepted amount and product comes from server-side, versioned state.
7. Stripe and merchant webhooks are signature-verified and idempotent.
8. Session authorization rechecks base offer, origin, ownership, active state,
   Stripe readiness, and config version against aggregates in the Organisation DO.
   A projected public read can display terms but cannot authorize them.

## Trust boundaries

Treat all of these as untrusted input:

- merchant-page DOM and JavaScript
- `offer_id`, `session_id`, email, notes, and proposal JSON
- `Origin`, although browsers constrain it
- Turnstile token until Siteverify succeeds
- Clerk token until server verification succeeds
- product names and descriptions imported from Stripe
- Stripe webhook until signature verification succeeds
- every queue message until its schema and idempotency key are checked
- every `postMessage` until sender origin, source window, type, and schema match

The merchant controls their own page, so Lets Haggle cannot protect a customer
from a malicious merchant page that draws a fake interface around or instead of
the real iframe. The trusted Lets Haggle origin, merchant identity, and Stripe
Checkout branding should remain visible inside the dialog.

## Embed isolation and origin handshake

Use a stable loader script that mounts a button or allows the merchant's own button
to call `window.LetsHaggle.open({ offerId })`. The preferred result renders the
dialog inside a cross-origin iframe on a Lets Haggle domain. The iframe provides
stronger DOM, style, and token isolation than an open Shadow DOM.

For the hackathon, the copied widget's Shadow DOM is an explicit fallback if iframe
integration threatens the working end-to-end result. In that case keep participant
tokens inside the widget module closure, document that the merchant page remains a
trusted host, and make iframe isolation the first post-hackathon security change.

An iframe changes Turnstile hostname semantics. Turnstile sees the Lets Haggle
iframe hostname, not the merchant hostname. Therefore use two separate proofs:

1. The host-page loader calls `POST /v1/embed/bootstrap` directly. The browser
   supplies the merchant `Origin`. The Embed Worker routes the self-routing
   `offer_id` to its Organisation DO and exact-matches that origin against the
   DO-local serving projection. It returns a short-lived, single-use, signed
   bootstrap grant bound to `offer_id`, normalized origin, nonce, and config
   version. Session authorization later rechecks every value against aggregate
   state, so projection lag cannot authorize stale terms.
2. The iframe runs Turnstile. The Gateway validates Siteverify `success`, action,
   expected Lets Haggle iframe hostname, token length, and token freshness. Session
   request consumes both the origin grant and the Turnstile token.

The Widget Worker sends the resolved Siteverify result to the control plane over a
trusted service binding with internal authentication. The public browser cannot
submit a boolean claiming that Turnstile passed.

Cloudflare requires server-side Siteverify. Turnstile tokens expire after five
minutes and are single use. Validate action and hostname, set timeouts, and fail
closed. See [Cloudflare's Siteverify guidance](https://developers.cloudflare.com/turnstile/get-started/server-side-validation/).

### Origin rules

- require an absolute HTTPS origin in live mode
- compare parsed, canonical scheme, hostname, and effective port
- ignore URL paths because an Origin has no path
- reject missing, opaque, or `null` origins
- reject credentials, fragments, and query strings in stored origin entries
- strip one trailing DNS dot and normalize IDNs deliberately
- make localhost an explicit test-mode exception
- fail closed when the allowlist is empty
- do not use `Referer` as an authorization fallback
- avoid wildcard subdomains in the first release
- return the exact allowed origin, never `*`, and include `Vary: Origin`

Allowed origins reduce casual third-party embedding. They are not API
authentication because a non-browser client can set arbitrary headers.

### `postMessage` rules

- use an exact `targetOrigin`, never `*`
- check `event.origin` and `event.source`
- validate a small, versioned message schema
- never pass customer tokens or deal details to the host page
- limit messages to open, close, resize, bootstrap grant, checkout navigation, and
  non-sensitive completion status
- cap message size and ignore unknown message types

The iframe response should set a per-offer `frame-ancestors` policy where practical.
The host needs documented `script-src`, `frame-src`, and `connect-src` additions.
Content blockers and CSP failures need a clear fallback link to open the experience
on the first-party Lets Haggle site.

## Customer authorization and contact email

Email plus Turnstile is insufficient identity proof because anyone can type
another person's address. The MVP therefore makes a narrower claim: it accepts a
customer-supplied contact address like a contact form, labels it unverified, and
authorizes negotiation with a separate random participant credential.

Recommended flow:

1. Normalize and validate the contact address conservatively.
2. Apply Turnstile, origin, grant, email-HMAC, IP, offer, and account budgets before
   accepting the request or sending email.
3. Strongly authorize the Offer and initialize an active Session DO.
4. Issue a short-lived participant access token scoped to that session, customer
   participant ID, role, and token version.
5. Generate a 256-bit random resume token, store only its hash, and give it a short
   expiry.
6. Enqueue one customer acknowledgement with a single-use resume link. Update the
   owner inbox without sending an owner email while the customer has the turn.
7. Send the owner a notification with a Clerk-protected route after a customer
   counter makes the session actionable.
8. Let the customer negotiate immediately in the originating widget. Email
   delivery and link consumption are not activation gates.
9. If the resume link is used, confirm with a first-party POST, consume the secret,
   rotate the participant token version, and redirect to a clean URL.

Do not place the email in a URL, DO name, log field, analytics event, or raw
rate-limit key. Store the address encrypted for delivery, a safe masked display for
owner UI, plus a keyed HMAC for deduplication and abuse budgets. Wherever the
address appears, label it `Customer supplied, not verified`. Do not apply
provider-specific transformations such as removing Gmail dots or plus tags.

The iframe should keep its participant token in memory or its own session storage
and send it in an Authorization header. Do not depend on third-party cookies, which
may be blocked or partitioned in an embedded context.

## Owner identity and Clerk authorization

Clerk authenticates the dashboard user. Lets Haggle authorizes domain actions.

At offer creation, store:

- `created_by_user_id`
- `owner_user_id`, initially identical and immutable in the first release
- `clerk_organization_id`

Every owner request must verify the Clerk token server-side, then require an exact
match on organization and owner user ID from authoritative state. A frontend role
check is never enough. Clerk recommends server-side checks for sensitive data. See
[Clerk authorization checks](https://clerk.com/docs/guides/secure/authorization-checks).

Clerk organization webhooks should be signature-verified and used to suspend an
offer when its creator loses the required organization membership. A later
ownership transfer must be explicit, reauthenticated, audited, and notify both old
and new owners. Silent admin takeover is not acceptable.

Owner notification links use a normal route such as
`/haggles/hgl_live_xxx`. After Clerk sign-in, the server performs authorization.
The link itself has no signature or capability.

## Abuse controls

Apply layered limits. No single signal is sufficient.

| Boundary            | Suggested dimensions                                    |
| ------------------- | ------------------------------------------------------- |
| Offer config read   | offer ID, IP prefix, origin                             |
| Bootstrap grant     | offer ID, exact origin, IP prefix                       |
| Session request     | offer ID, origin, IP prefix, email HMAC                 |
| Customer email send | email HMAC, offer ID, account ID, rolling global budget |
| Resume-link consume | token hash and IP anomaly signal                        |
| Proposal command    | session ID, participant ID, command count               |
| Owner notifications | session ID, request key, proposal version, channel      |
| Checkout creation   | agreement version and connected account                 |

Suggested product rules:

- one active session per offer and submitted-email HMAC by default
- a resume-link send cooldown and daily email-send cap
- per-offer and per-account concurrent-session caps
- deduplicate owner counter notifications by session ID, proposal version, and channel
- maximum proposals and maximum session lifetime
- maximum items, quantities, note length, and serialized command size
- progressive delay or block after repeated out-of-policy offers
- owner pause switch and account-wide emergency stop
- dead-letter queue with an operator replay path

Return generic responses that do not reveal whether an email already has a session
or which exact rate-limit dimension fired.

## Commercial abuse and fairness

- Customers can probe hidden floors using multiple emails. Rate limits slow this
  but cannot eliminate it. Merchants must assume accepted deals may be shared.
- Owners can abuse negotiation to collect leads without making reasonable offers.
  Show response-time history and let customers report or close a session.
- Artificial deadlines, fake competing buyers, and fabricated owner presence are
  prohibited.
- Do not infer willingness to pay from device, location, browsing history,
  demographics, or behavioural analytics.
- Use the same configured policy for every customer of an offer. Owner decisions
  remain auditable.
- Do not expose another customer's price or use it as a manipulative comparison.
- Keep marketing consent separate from the email needed to run the session.

## Payment and webhook security

- Build Checkout parameters from the frozen server agreement only.
- Verify Stripe signatures over the raw body and use the correct Connect endpoint
  secret.
- Check top-level connected account, `livemode`, Checkout Session ID, amount,
  currency, agreement version, and terms hash.
- Route account and catalog events through the strong Stripe account registry;
  route Checkout events through signed session metadata.
- Include the Stripe event ID in the result command and let the aggregate
  deduplicate it as part of the state transition before any effects are emitted.
- Retrieve current Stripe objects when event order or payload completeness is
  insufficient.
- Sign merchant webhooks, include timestamp and event ID, and retry idempotently.
- Support secret rotation with overlapping current and previous signing keys.
- Never log Stripe secrets, resume tokens, participant tokens, raw webhook
  bodies containing personal data, or full customer email addresses.

## Content safety

Imported Stripe content and participant notes are untrusted plain text.

- escape all content by default
- no HTML or Markdown in the first release
- normalize control characters
- enforce grapheme and byte limits
- reject dangerous URLs and images rather than proxying them
- use a strict CSP on dashboard and iframe applications
- keep product descriptions out of notification subject lines

## Privacy and retention

Define and publish retention before launch. A reasonable starting policy is:

- abandoned, declined, or expired unpaid sessions: 90 days, then delete personal
  fields
- paid agreement and payment references: retain according to merchant, accounting,
  legal, and dispute requirements
- security logs: short, documented retention with IP minimization
- product analytics: pseudonymous and never used to choose an individual's price

Support access and deletion workflows across Organisation and Session DO storage,
email provider data, analytics, and backups. Offer data is part of Organisation
storage. Preserve only a non-personal terms hash where legal deletion permits it.

Before launch, complete a data map, processor agreement set, privacy notice,
incident plan, and jurisdiction-specific legal review. Human negotiation is not
automatically exempt from consumer, equality, contract, tax, privacy, or marketing
rules.
