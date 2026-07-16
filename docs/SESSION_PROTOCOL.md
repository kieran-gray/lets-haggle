# Session protocol

## Why proposals are immutable snapshots

Two people editing a shared cart field by field creates ambiguous ownership and
race conditions. Lets Haggle instead treats every turn as a complete commercial
proposal. A proposal replaces the prior proposal; it never mutates it.

Sending a proposal is an explicit statement that the sender accepts those terms.
The recipient has two choices:

- accept that exact version, which reaches agreement; or
- send a complete counterproposal, which invalidates the prior proposal.

This gives "both accepted" semantics without a fragile pair of checkboxes. The
sender accepted by pressing "Send this offer" and the recipient accepts by
pressing "Accept and continue to checkout."

## Participants

| Role       | Identity                                                                                   |
| ---------- | ------------------------------------------------------------------------------------------ |
| `customer` | Random participant ID plus a scoped session token issued after the Turnstile-gated request |
| `owner`    | Clerk user ID copied from the offer's immutable creator ID                                 |
| `system`   | Signed internal caller limited to initialization, expiry, notification, and Checkout commands |

The owner invite URL is only a route. It carries no authorization. The dashboard
must verify the Clerk session and require both `org_id` and exact `owner_user_id`
before returning session data.

The submitted email is contact information, not customer identity. The MVP does
not require email verification before negotiation. The trusted widget gateway
issues the customer participant token after Turnstile, origin, grant, and Offer
authorization succeed. The owner may see a masked address labelled `Customer
supplied, not verified`; no owner decision may treat it as a verified identity.

## Session state

```mermaid
stateDiagram-v2
    [*] --> active_customer_turn: session initialized
    active_customer_turn --> active_owner_turn: customer counters
    active_owner_turn --> active_customer_turn: owner counters
    active_customer_turn --> agreed: customer accepts owner proposal
    active_owner_turn --> agreed: owner accepts customer proposal
    agreed --> checkout_pending: Lets Haggle Checkout configured
    checkout_pending --> checkout_ready: Stripe session prepared
    checkout_pending --> checkout_attention: preparation needs owner action
    checkout_attention --> checkout_pending: owner retries or repairs mapping
    checkout_ready --> checkout_pending: Stripe session expired and is regenerated
    checkout_ready --> [*]: customer enters merchant payment flow
    agreed --> [*]: merchant retrieves agreement for its own flow
    active_customer_turn --> declined
    active_owner_turn --> declined
    active_customer_turn --> expired
    active_owner_turn --> expired
    declined --> [*]
    expired --> [*]
```

`agreed` is the last commercial fact owned by Lets Haggle. Checkout preparation is
an optional integration state attached to that immutable agreement. A Checkout
redirect, return, or merchant callback cannot add a `paid` state.

An owner-configured baseline is the initial proposal. It is pre-authorized by the
offer creator, so the customer can either buy the baseline immediately or make the
first counteroffer even when the owner is offline.

## Session fields

```text
session_id
environment
organisation_id
offer_id
offer_config_version
owner_user_id
customer_participant_id
customer_contact_email_ciphertext
customer_email_hmac
customer_contact_status = unverified
customer_resume_secret_hash
customer_resume_expires_at
customer_token_version
status
turn
session_version
current_proposal_version
current_proposal
agreement
checkout
created_at
initialized_at
last_activity_at
expires_at
```

The offer snapshot also contains hidden negotiation constraints. Browser snapshots
contain only the products, terms, proposal history, status, and role-appropriate
actions.

## Proposal shape

```json
{
  "proposal_version": 4,
  "based_on_version": 3,
  "proposer": "customer",
  "currency": "gbp",
  "billing_mode": "subscription",
  "items": [
    {
      "item_id": "itm_support",
      "stripe_product_id": "prod_...",
      "kind": "recurring_flat",
      "quantity": 1,
      "unit_amount": 7900,
      "interval": "month",
      "entitlement_terms": {
        "support_level": "priority"
      }
    }
  ],
  "one_time_total": 0,
  "recurring_total": 7900,
  "note": "We do not need the analytics add-on.",
  "terms_version": "terms_2026_07",
  "created_at": "2026-07-16T12:00:00Z"
}
```

Amounts are integer minor units. Totals are computed by the domain and never
accepted from the client. A proposal contains a stable internal `item_id`; Stripe
IDs are integration references, not domain identity.

## Negotiation policy

Each offer defines server-only constraints per item:

- required, optional, or mutually exclusive
- customer may include or remove
- minimum and maximum quantity
- customer may suggest a unit amount
- minimum, maximum, and increment in minor units
- owner override permissions
- fixed one-time or recurring kind
- billing interval and currency
- dependency and bundle rules
- entitlement payload schema

The public UI may say which fields are negotiable, but it does not reveal a hidden
floor. A rejected value should receive a neutral, actionable response such as
"That amount is outside the available range" rather than disclosing the nearest
accepted boundary.

Policy must not vary from personal data or behaviour. If the merchant wants
segments, publish separate offers with explicit eligibility and terms instead of
quietly changing one customer's floor.

## Commands

`RequestHaggleSession` is decided by the Organisation DO's SessionRequest
aggregate. It freezes the authoritative Offer snapshot and produces the
process-manager effect that invokes the first command below.

| Command                              | Actor             | Key checks                                                                           |
| ------------------------------------ | ----------------- | ------------------------------------------------------------------------------------ |
| `InitializeHaggleSession`            | system effect     | creating state, matching session ID, complete authorized snapshot                    |
| `RequestCustomerResumeLink`          | customer          | scoped token, cooldown, send count, active session                                   |
| `ResumeCustomerSession`              | system boundary   | one-time resume hash, unexpired, unused, matching session                            |
| `MakeCounterProposal`                | customer or owner | actor identity, current turn, expected session version, policy-valid complete basket |
| `AcceptProposal`                     | customer or owner | recipient role, exact current proposal version, expected session version             |
| `DeclineHaggleSession`               | customer or owner | active state and actor permissions                                                   |
| `CloseHaggleSession`                 | owner             | exact owner identity and reason                                                      |
| `RecordNotificationDeliveryAccepted` | system            | matching stable message ID and notification type                                     |
| `RecordNotificationDeliveryFailed`   | system            | matching stable message ID, terminal reason code, and notification type              |
| `RecordCheckoutPrepared`             | system            | matching agreement version, connected account, amount, and idempotency key           |
| `RecordCheckoutAttention`            | system            | matching agreement and safe public reason code                                       |
| `RequestCheckoutRegeneration`        | customer or owner | existing agreement, expired Checkout, valid quote                                    |
| `ExpireHaggleSession`                | system alarm      | stored deadline has passed                                                           |

All commands carry a unique command ID. Mutating participant commands also carry
`expected_session_version`. A version mismatch returns the new sanitized snapshot
and does not partially apply the command.

## Domain events

- `HaggleSessionInitialized`
- `CustomerResumeLinkRequested`
- `CustomerSessionResumed`
- `NotificationDeliveryAccepted`
- `NotificationDeliveryFailed`
- `CounterProposalMade`
- `ProposalAccepted`
- `AgreementReached`
- `HaggleSessionDeclined`
- `HaggleSessionClosed`
- `CheckoutRequested`
- `CheckoutPrepared`
- `CheckoutAttentionRequired`
- `CheckoutRegenerationRequested`
- `HaggleSessionExpired`

Events are immutable facts. The browser receives current state and exact command
results, not this event stream.

The full cross-DO and external-effect mapping is in
[EVENT_SOURCING_FLOWS.md](EVENT_SOURCING_FLOWS.md).

## Acceptance invariants

1. Only the recipient of the current proposal can accept it.
2. Acceptance names the exact proposal version and terms hash.
3. A counterproposal replaces the current proposal and makes earlier acceptance
   impossible.
4. Agreement is a single serialized state transition in the Session DO.
5. Once agreed, commercial fields are frozen. Neither participant can edit them.
6. Checkout is created only from the frozen server-side agreement.
7. If the terms must change, both parties start a new proposal cycle or a new
   session. Never silently edit an agreed deal.

The agreement record contains the full proposal, both participant IDs, timestamps,
the offer config version, terms version, and a canonical `terms_hash`.

## Merchant agreement access

The owning merchant may retrieve the frozen agreement through a server-to-server
authenticated query. The query authorizes an organisation-scoped integration key,
resolves the opaque agreement ID to its Session DO, proves that the Session belongs
to that organisation, and returns only the accepted manifest. Unknown agreements
and cross-organisation requests use the same response.

The query is side-effect free. It does not record payment, fulfilment, or even that
the merchant used the result. The response excludes hidden policy, participant
tokens, decrypted contact data, and every mutable field from the current Offer.

## Concurrency examples

### Both parties counter at once

Only the actor whose turn it is can succeed. The other command is rejected with the
new state. If two commands from the current actor race, `expected_session_version`
allows exactly one to win.

### Customer accepts while owner counters

The Session DO serializes the requests. Whichever valid command commits first
wins. The second sees a version mismatch or a non-active state. The UI refreshes
and clearly states what happened.

### Double click or reconnect retry

The command ID returns the recorded result. It does not create a second proposal,
agreement, or Checkout request.

### Owner changes the base offer during a session

Nothing in the live session changes. It uses its frozen config snapshot. The owner
can close the session explicitly, with an auditable reason, if continuing would be
unsafe.

## Time and expiry rules

Suggested defaults:

- customer resume link: 30 minutes and single use
- active negotiation: 7 days since initialization
- reminder: after 24 hours waiting on a turn, subject to quiet hours
- Checkout Session: configured Stripe expiry within Stripe's allowed range
- agreed quote: 24 hours unless the offer explicitly states another duration

Store absolute timestamps. Durable Object alarms are wake-up mechanisms, not the
source of time truth. Every request rechecks the stored deadline before acting.

If a Stripe Checkout Session expires while the agreement remains valid, regenerate
it with a new checkout-attempt ID but the same agreement version. If the quote has
expired, require both parties to agree again.

## Reconnect and notification behavior

- Reconnect always starts with `GetSessionSnapshot`.
- The initial owner notification is deduplicated by session and request key. It
  links to the active session immediately and contains no full customer address.
- A notification says whose turn it is and links to the route, but does not contain
  a bearer credential for the owner.
- Customer email contains a single-use resume exchange token. A first-party
  interstitial confirms the resume action before a POST consumes it, rotates the
  participant token version, redirects to a clean URL, and prevents link-prefetch
  scanners from consuming it.
- Turn reminders are deduplicated by session, proposal version, recipient, and
  notification channel.
- Presence, typing, and read receipts are optional ephemeral hints. They do not
  affect turns or legal acceptance.
