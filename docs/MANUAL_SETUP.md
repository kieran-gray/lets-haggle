# Manual sandbox setup

This checklist takes the current Lets Haggle runtime from a local build to a
Cloudflare-hosted sandbox using Clerk development credentials, Stripe test mode,
Cloudflare Turnstile, and Cloudflare Email Service.

Do not use this setup for live payments. Self-serve Stripe Connect onboarding,
catalog synchronization, Connect lifecycle handling, and explicit test versus
live environment enforcement are not complete.

The static site in `apps/marketing` is outside this product sandbox checklist. Do
not deploy it until its domain and hosting resources have been provisioned.

## 1. Record the deployment values

Choose the public addresses before configuring providers. The examples below are
placeholders.

- [ ] Owner dashboard: `https://app.example.com`
- [ ] Widget and customer resume routes: `https://haggle.example.com`
- [ ] Merchant agreement API: `https://api.example.com`
- [ ] Notification sender: `notifications@example.com`
- [ ] Test merchant origin: `https://merchant.example.com`

The Cloudflare `workers.dev` addresses can be used for the first sandbox run.
Offer origins and Stripe return URLs must still be exact HTTPS values.

## 2. Finish Clerk setup

- [x] Configure a custom Clerk session token that exposes the active organisation
      ID and role as `org_id` and `org_role`.
- [x] Use a Clerk development instance for the sandbox.
- [ ] Enable the required owner sign-in methods.
- [ ] Enable Organizations and require organization membership.
- [ ] Allow owners to create organizations.
- [ ] Ensure the organization creator receives the Admin role.
- [ ] Create a test owner with a verified email address.
- [ ] Create a test organization and record its `org_...` ID.
- [ ] Copy the Clerk publishable key, secret key, and Frontend API URL.
- [ ] Preview a session token with the test organization active and confirm that
      `org_id` and `org_role` are populated.

Update `services/auth-service/wrangler.jsonc`:

- [ ] Replace the placeholder `AUTH_ISSUERS.clerk.issuer_url` with the exact
      Frontend API URL used as the Clerk JWT `iss` value.
- [ ] Keep `jwks_path` as `.well-known/jwks.json`.
- [ ] Remove the empty `audience` property unless a Clerk token audience has been
      configured deliberately. If one is configured, use the exact value.
- [ ] Replace `ALLOWED_ORIGINS` with the owner dashboard origin.

Configure `apps/cloud/web`:

- [ ] Set `PUBLIC_URL` to the owner dashboard URL.
- [ ] Add `PUBLIC_CLERK_PUBLISHABLE_KEY` as a normal Worker variable.
- [ ] Add `CLERK_SECRET_KEY` as a Worker secret.
- [ ] Optionally set `PUBLIC_CLERK_SIGN_IN_URL=/sign-in` and
      `PUBLIC_CLERK_SIGN_UP_URL=/sign-up`.

Configure `CLERK_SECRET_KEY` on `apps/cloud/workflows` as well. Workflows uses it
to retrieve the verified email address for an owner notification.

Before using a Clerk production instance, add its production Frontend API domain
to `apps/cloud/web/src/lib/security-headers.ts`. The current policy permits the
Clerk development domain but does not know the future production domain.

Clerk references:

- [Astro setup](https://clerk.com/docs/astro/getting-started/quickstart)
- [Organization settings](https://clerk.com/docs/guides/organizations/configure)
- [Session tokens](https://clerk.com/docs/guides/sessions/session-tokens)

## 3. Authenticate Wrangler

From the repository root:

```sh
npx wrangler login
npx wrangler whoami
```

- [ ] Confirm that Wrangler selected the intended Cloudflare account.
- [ ] Record the Cloudflare account ID for email delivery and CI.

Do not add an `account_id` or deployment route to the marketing site until its
Cloudflare resources have been provisioned.

## 4. Create Cloudflare resources

Create one KV namespace for single-use widget grants and one for Clerk JWKS
caching:

```sh
npx wrangler kv namespace create lets-haggle-widget-kv
npx wrangler kv namespace create lets-haggle-auth-jwks-cache
```

- [ ] Put the first namespace ID in `apps/cloud/widget/wrangler.jsonc` as the
      `WIDGET_KV` ID.
- [ ] Put the second namespace ID in `services/auth-service/wrangler.jsonc` as the
      `LETS_HAGGLE_AUTH_JWKS_CACHE` ID.
- [ ] Create separate KV namespaces if a second remote environment will run
      alongside the sandbox.

Create the two queues using the names already declared by the producer and
consumer Workers:

```sh
npx wrangler queues create lets-haggle-commerce-queue
npx wrangler queues create lets-haggle-notification-queue
```

- [ ] Confirm both queues appear in the Cloudflare dashboard.
- [ ] Do not create Durable Objects manually. The `v1` control-plane migration
      creates `Organisation` and `HaggleSessionDurableObject`.
- [ ] Do not create D1, R2, Vectorize, Workers AI, or additional queue resources.

Cloudflare references:

- [KV commands](https://developers.cloudflare.com/kv/reference/kv-commands/)
- [Queues setup](https://developers.cloudflare.com/queues/get-started/)
- [Wrangler configuration](https://developers.cloudflare.com/workers/wrangler/configuration/)

## 5. Configure active Worker bindings and domains

Replace the remaining placeholders in the five active Wrangler configurations:

- `apps/cloud/web/wrangler.jsonc`
- `apps/cloud/widget/wrangler.jsonc`
- `apps/cloud/worker/wrangler.jsonc`
- `apps/cloud/workflows/wrangler.jsonc`
- `services/auth-service/wrangler.jsonc`

Required changes:

- [ ] Change the web `BACKEND` service target from
      `lets-haggle-cloud-worker-dev` to `lets-haggle-cloud-worker` for the default
      deployment.
- [ ] Set the control-plane `ALLOWED_ORIGINS` to the owner dashboard origin.
- [ ] Set the auth service `ALLOWED_ORIGINS` to the owner dashboard origin.
- [ ] Add the web custom domain to the web Worker.
- [ ] Add the widget custom domain to the widget Worker.
- [ ] Add the API custom domain to the control-plane Worker if merchants will use
      the agreement API.
- [ ] Keep Workflows private as a queue consumer.
- [ ] Keep the auth service private behind its service binding.

Prefer keeping custom domains in Wrangler as the deployment source of truth:

```jsonc
"routes": [{ "pattern": "app.example.com", "custom_domain": true }]
```

Use the corresponding hostname in each public Worker. Cloudflare creates the DNS
record and certificate for a Worker Custom Domain.

Cloudflare reference:

- [Worker Custom Domains](https://developers.cloudflare.com/workers/configuration/routing/custom-domains/)

## 6. Create the Turnstile widget

- [ ] Create a dedicated Turnstile widget for the sandbox.
- [ ] Add every merchant hostname where the Lets Haggle widget will render.
- [ ] Enter hostnames without a scheme, port, path, or wildcard.
- [ ] Put the public site key in
      `apps/cloud/widget/wrangler.jsonc` as
      `CLOUDFLARE_TURNSTILE_SITE_KEY`.
- [ ] Add the private key to the widget Worker as
      `CLOUDFLARE_TURNSTILE_SECRET_KEY`.
- [ ] Leave `CLOUDFLARE_SITEVERIFY_URL` unchanged.
- [ ] Create a separate Turnstile widget before adding a production environment.

The widget verifies both the `haggle-session` action and the exact merchant
hostname returned by Siteverify.

Cloudflare references:

- [Turnstile setup](https://developers.cloudflare.com/turnstile/get-started/)
- [Hostname management](https://developers.cloudflare.com/turnstile/additional-configuration/hostname-management/)

## 7. Configure Cloudflare Email Service

- [ ] Ensure the notification domain uses Cloudflare DNS.
- [ ] Open **Compute > Email Service > Email Sending**.
- [ ] Onboard the notification domain.
- [ ] Wait for the sending DNS records to verify.
- [ ] Create an API token with `Email Sending: Edit`, scoped to the intended
      Cloudflare account.
- [ ] Choose a sender address on the onboarded domain.
- [ ] Send one provider-level test email before connecting the Workflows Worker.

Configure these Workflows values:

| Name                         | Type     | Value                               |
| ---------------------------- | -------- | ----------------------------------- |
| `CLOUDFLARE_ACCOUNT_ID`      | Variable | The account that owns Email Sending |
| `CLOUDFLARE_EMAIL_API_TOKEN` | Secret   | Token with `Email Sending: Edit`    |
| `HAGGLE_EMAIL_FROM`          | Variable | The onboarded notification sender   |
| `HAGGLE_OWNER_URL`           | Variable | Owner dashboard base URL            |
| `HAGGLE_CUSTOMER_URL`        | Variable | Widget and customer resume base URL |

Cloudflare references:

- [Onboard a sending domain](https://developers.cloudflare.com/email-service/configuration/domains/)
- [Send email through the REST API](https://developers.cloudflare.com/email-service/api/send-emails/rest-api/)

## 8. Generate and place application secrets

Generate independent high-entropy values and retain them in a password manager.
Do not put secrets in `vars`, Wrangler source, Git, shell history, or the marketing
configuration.

| Secret                             | Worker placement         | Relationship                                |
| ---------------------------------- | ------------------------ | ------------------------------------------- |
| `HAGGLE_GATEWAY_SECRET`            | Widget and control plane | Use exactly the same value in both Workers  |
| `HAGGLE_TOKEN_SECRET`              | Widget                   | Use at least 32 random bytes                |
| `HAGGLE_CONTACT_ENCRYPTION_SECRET` | Widget and Workflows     | Use exactly the same value in both Workers  |
| `CLOUDFLARE_TURNSTILE_SECRET_KEY`  | Widget                   | Copy from the sandbox Turnstile widget      |
| `HAGGLE_MERCHANT_AGREEMENT_KEYS`   | Control plane            | JSON array scoped by Clerk organization     |
| `CLERK_SECRET_KEY`                 | Web and Workflows        | Copy the Clerk development secret into both |
| `STRIPE_SECRET_KEY`                | Workflows                | Use the Stripe platform sandbox secret      |
| `CLOUDFLARE_EMAIL_API_TOKEN`       | Workflows                | Use the Email Sending token                 |

The merchant agreement credential secret is a JSON array:

```json
[
  {
    "key": "<random-merchant-key-at-least-24-characters>",
    "organisation_id": "org_..."
  }
]
```

- [ ] Use the exact Clerk organization ID.
- [ ] Give each merchant a separate random key.
- [ ] Store the merchant copy in its server-side secret store.
- [ ] Remember that adding a merchant currently requires updating this static
      control-plane secret.

Each Worker stores its own encrypted copy of a shared secret. Adding a value to
one Worker does not make it available to another. Use Worker settings or
`wrangler secret put` for each target.

Cloudflare reference:

- [Worker secrets](https://developers.cloudflare.com/workers/configuration/secrets/)

## 9. Prepare a Stripe test merchant

The current MVP uses a manually prepared connected account. It does not yet offer
self-serve Connect onboarding or catalog import.

- [ ] Create or select a Stripe sandbox for the Lets Haggle platform.
- [ ] Enable Stripe Connect.
- [ ] Complete the platform profile required to create connected accounts.
- [ ] Create a Standard connected test account from the Connected accounts page.
- [ ] Complete its test onboarding and confirm that charges are enabled.
- [ ] Configure the connected account's Checkout branding.
- [ ] Create the test Products under the connected account, not under the platform
      account.
- [ ] Record the connected account ID, beginning with `acct_`.
- [ ] Record each required Product ID, beginning with `prod_`.
- [ ] Copy the platform sandbox secret key into the Workflows Worker as
      `STRIPE_SECRET_KEY`.

Configure a Stripe-hosted offer in the owner dashboard with:

- [ ] Checkout owner set to **Lets Haggle creates Stripe Checkout**.
- [ ] The connected test account ID.
- [ ] A Product ID from that connected account for every offer item.
- [ ] An exact HTTPS success URL controlled by the merchant.
- [ ] An exact HTTPS cancel URL controlled by the merchant.
- [ ] Positive baseline amounts and negotiation bounds.

The Price ID field is informational in the current Checkout path. Checkout uses
the Product ID and immutable negotiated inline `price_data`.

Do not configure a Lets Haggle payment webhook. The merchant configures and owns
its payment, subscription, refund, dispute, and fulfilment webhooks. Lets Haggle
records only Checkout preparation and handoff.

An offer using `merchant_managed` can skip Stripe setup. The merchant retrieves
the accepted agreement through the authenticated agreement endpoint and constructs
its own payment flow.

Stripe references:

- [Manage connected accounts](https://docs.stripe.com/connect/dashboard/managing-individual-accounts)
- [Standard connected accounts](https://docs.stripe.com/connect/accounts)
- [Direct-charge Checkout](https://docs.stripe.com/connect/direct-charges)

## 10. Deploy in dependency order

Run the repository checks before the first remote deployment:

```sh
npm run check
npm run test
npm run build
```

Deploy the active Workers in binding dependency order:

```sh
npm run deploy --workspace=services/auth-service
npm run deploy --workspace=apps/cloud/worker
npm run deploy --workspace=apps/cloud/workflows
npm run deploy --workspace=apps/cloud/widget
npm run deploy --workspace=apps/cloud/web
```

- [ ] Add each Worker's secrets immediately after its first deployment and before
      allowing traffic or queue messages.
- [ ] Confirm the control plane resolves the auth service binding.
- [ ] Confirm Workflows resolves both external Durable Object bindings.
- [ ] Confirm the widget resolves the control-plane service binding.
- [ ] Confirm the web Worker resolves the production control-plane service
      binding.
- [ ] Confirm observability logs are enabled for the active Workers.

## 11. Run the sandbox acceptance check

- [ ] Open the owner dashboard in a clean browser.
- [ ] Sign in with the verified Clerk test owner.
- [ ] Create or select the test organization.
- [ ] Confirm organization selection opens the negotiation desk directly.
- [ ] Create an offer and add the exact merchant HTTPS origin.
- [ ] Configure either Stripe-hosted or merchant-managed handoff.
- [ ] Activate the offer.
- [ ] Load `/v1/embed.js` on the merchant page using the generated offer ID.
- [ ] Start a customer session from a separate private browser.
- [ ] Confirm the customer resume email arrives.
- [ ] Confirm the owner notification arrives.
- [ ] Exchange counterproposals from both browsers.
- [ ] Refresh and reconnect both browsers without losing state.
- [ ] Accept one exact proposal.
- [ ] For Stripe-hosted handoff, open Checkout and confirm the connected account,
      Product, currency, and amount are correct.
- [ ] Repeat the Checkout action and confirm one logical Checkout Session is
      returned for the agreement attempt.
- [ ] Retrieve the agreement with the merchant bearer credential from
      `GET /api/v1/agreements/{agreement_id}`.
- [ ] Confirm the merchant receives Stripe payment events and Lets Haggle never
      presents the agreement as paid.

## 12. Live deployment hold points

Do not replace sandbox credentials with live credentials until all of these exist:

- [ ] Explicit Stripe test and live environment separation in offer and session
      state.
- [ ] Self-serve or operationally controlled Connect onboarding.
- [ ] Connected-account status and deauthorization handling.
- [ ] Catalog import and freshness checks.
- [ ] Production Clerk domain support in the web content security policy.
- [ ] A production secret-rotation and merchant-key lifecycle.
- [ ] A completed Stripe test-mode idempotency exercise.
- [ ] Legal and commercial confirmation of the direct-charge responsibility
      model.
