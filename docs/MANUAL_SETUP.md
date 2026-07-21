# Manual sandbox setup

This checklist takes the current Lets Haggle runtime from a local build to a
Cloudflare-hosted sandbox using Clerk development credentials, Stripe test mode,
Cloudflare Turnstile, and Cloudflare Email Service.

Do not use this setup for live payments. Stripe App authorization, catalog
synchronization, and test versus live connection records are implemented, but the
credentialed Stripe sandbox and idempotency acceptance exercise is still required.

The static site in `apps/marketing` is outside this product sandbox checklist. Do
not deploy it until its domain and hosting resources have been provisioned.

## 1. Record the deployment values

Choose the public addresses before configuring providers. The examples below are
placeholders.

- [x] Owner dashboard: `https://app.example.com`
- [x] Widget and customer resume routes: `https://haggle.example.com`
- [x] Merchant agreement API: `https://api.example.com`
- [x] Notification sender: `notifications@example.com`
- [x] Test merchant origin: `https://merchant.example.com`

The Cloudflare `workers.dev` addresses can be used for the first sandbox run.
Offer origins and Stripe return URLs must still be exact HTTPS values.

## 2. Finish Clerk setup

- [x] Configure a custom Clerk session token that exposes the active organisation
      ID and role as `org_id` and `org_role`.
- [x] Use a Clerk development instance for the sandbox.
- [x] Enable the required owner sign-in methods.
- [x] Enable Organizations and require organization membership.
- [x] Allow owners to create organizations.
- [x] Ensure the organization creator receives the Admin role.
- [x] Create a test owner with a verified email address.
- [x] Create a test organization and record its `org_...` ID.
- [x] Copy the Clerk publishable key, secret key, and Frontend API URL.
- [x] Preview a session token with the test organization active and confirm that
      `org_id` and `org_role` are populated.

Update `services/auth-service/wrangler.jsonc`:

- [x] Replace the placeholder `AUTH_ISSUERS.clerk.issuer_url` with the exact
      Frontend API URL used as the Clerk JWT `iss` value.
- [x] Keep `jwks_path` as `.well-known/jwks.json`.
- [x] Remove the empty `audience` property unless a Clerk token audience has been
      configured deliberately. If one is configured, use the exact value.
- [x] Replace `ALLOWED_ORIGINS` with the owner dashboard origin.

Configure `apps/cloud/web`:

- [x] Set `PUBLIC_URL` to the owner dashboard URL.
- [x] Add `PUBLIC_CLERK_PUBLISHABLE_KEY` as a normal Worker variable.
- [x] Add `CLERK_SECRET_KEY` as a Worker secret.
- [x] Optionally set `PUBLIC_CLERK_SIGN_IN_URL=/sign-in` and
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

- [x] Confirm that Wrangler selected the intended Cloudflare account.
- [x] Record the Cloudflare account ID for email delivery and CI.

Do not add an `account_id` or deployment route to the marketing site until its
Cloudflare resources have been provisioned.

## 4. Create Cloudflare resources

Create one KV namespace for single-use widget grants and one for Clerk JWKS
caching:

```sh
npx wrangler kv namespace create lets-haggle-widget-kv
npx wrangler kv namespace create lets-haggle-auth-jwks-cache
```

- [x] Put the first namespace ID in `apps/cloud/widget/wrangler.jsonc` as the
      `WIDGET_KV` ID.
- [x] Put the second namespace ID in `services/auth-service/wrangler.jsonc` as the
      `LETS_HAGGLE_AUTH_JWKS_CACHE` ID.
- [ ] Create separate KV namespaces if a second remote environment will run
      alongside the sandbox.

Create the two queues using the names already declared by the producer and
consumer Workers:

```sh
npx wrangler queues create lets-haggle-commerce-queue
npx wrangler queues create lets-haggle-notification-queue
```

- [x] Confirm both queues appear in the Cloudflare dashboard.
- [x] Do not create Durable Objects manually. The `v1` control-plane migration
      creates `Organisation` and `HaggleSessionDurableObject`.
- [x] Do not create D1, R2, Vectorize, Workers AI, or additional queue resources.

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

- [x] Change the web `BACKEND` service target from
      `lets-haggle-cloud-worker-dev` to `lets-haggle-cloud-worker` for the default
      deployment.
- [x] Set the control-plane `ALLOWED_ORIGINS` to the owner dashboard origin.
- [x] Set the auth service `ALLOWED_ORIGINS` to the owner dashboard origin.
- [x] Add the web custom domain to the web Worker.
- [x] Add the widget custom domain to the widget Worker.
- [x] Add the API custom domain to the control-plane Worker if merchants will use
      the agreement API.
- [x] Keep Workflows private as a queue consumer.
- [x] Keep the auth service private behind its service binding.

Prefer keeping custom domains in Wrangler as the deployment source of truth:

```jsonc
"routes": [{ "pattern": "app.example.com", "custom_domain": true }]
```

Use the corresponding hostname in each public Worker. Cloudflare creates the DNS
record and certificate for a Worker Custom Domain.

Cloudflare reference:

- [Worker Custom Domains](https://developers.cloudflare.com/workers/configuration/routing/custom-domains/)

## 6. Create the Turnstile widget

- [x] Create a dedicated Turnstile widget for the sandbox.
- [x] Put the public site key in
      `apps/cloud/widget/wrangler.jsonc` as
      `CLOUDFLARE_TURNSTILE_SITE_KEY`.
- [x] Add the private key to the widget Worker as
      `CLOUDFLARE_TURNSTILE_SECRET_KEY`.
- [x] Leave `CLOUDFLARE_SITEVERIFY_URL` unchanged.

The widget verifies both the `haggle-session` action and the exact merchant
hostname returned by Siteverify.

Cloudflare references:

- [Turnstile setup](https://developers.cloudflare.com/turnstile/get-started/)
- [Hostname management](https://developers.cloudflare.com/turnstile/additional-configuration/hostname-management/)

## 7. Configure Cloudflare Email Service

- [x] Ensure the notification domain uses Cloudflare DNS.
- [x] Open **Compute > Email Service > Email Sending**.
- [x] Onboard the notification domain.
- [x] Wait for the sending DNS records to verify.
- [x] Create an API token with `Email Sending: Edit`, scoped to the intended
      Cloudflare account.
- [x] Choose a sender address on the onboarded domain.
- [x] Send one provider-level test email before connecting the Workflows Worker.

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

| Secret                             | Worker placement         | Relationship                                | Done |
| ---------------------------------- | ------------------------ | ------------------------------------------- | ---- |
| `HAGGLE_GATEWAY_SECRET`            | Widget and control plane | Use exactly the same value in both Workers  |  x   |
| `HAGGLE_TOKEN_SECRET`              | Widget                   | Use at least 32 random bytes                |  x   |
| `HAGGLE_CONTACT_ENCRYPTION_SECRET` | Widget and Workflows     | Use exactly the same value in both Workers  |  x   |
| `CLOUDFLARE_TURNSTILE_SECRET_KEY`  | Widget                   | Copy from the sandbox Turnstile widget      |  x   |
| `CLERK_SECRET_KEY`                 | Web and Workflows        | Copy the Clerk development secret into both |  x   |
| `NANGO_SECRET_KEY`                 | Control plane, Workflows | Use the same Nango environment secret       |  x   |
| `NANGO_WEBHOOK_SECRET`             | Control plane            | Copy the Nango webhook signing secret       |  x   |
| `CLOUDFLARE_EMAIL_API_TOKEN`       | Workflows                | Use the Email Sending token                 |  x   |

The optional merchant agreement credential secret is a JSON array:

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

Omit the secret or set it to `[]` when merchant agreement retrieval is not needed.
The agreement endpoint then returns the same not-found response for every request.

Each Worker stores its own encrypted copy of a shared secret. Adding a value to
one Worker does not make it available to another. Use Worker settings or
`wrangler secret put` for each target.

Cloudflare reference:

- [Worker secrets](https://developers.cloudflare.com/workers/configuration/secrets/)

## 9. Prepare Nango and a Stripe test merchant

Lets Haggle uses a Stripe App installed into the merchant's existing account. Do
not enable Stripe Connect, create a Standard or Express connected account, or copy
a platform Stripe secret into Workflows.

Create the Stripe App:

- [ ] Create a Stripe App with OAuth API access and public distribution.
- [ ] Add `https://api.nango.dev/oauth/callback` as its allowed redirect URI.
- [ ] Add only `account_read`, `product_read`, `plan_read`,
      `checkout_session_read`, and `checkout_session_write`.
- [ ] Obtain the sandbox OAuth client ID and secret required by Nango.
- [ ] Create or select a merchant Stripe sandbox with Checkout branding.
- [ ] Create at least one fixed one-time Price and one fixed monthly or yearly
      recurring Price under Products in that merchant account.

Configure Nango:

- [ ] Create a `stripe-app-sandbox` integration using the Stripe sandbox OAuth
      credentials.
- [ ] While the app is unpublished, create
      `stripe-app-sandbox-external-live` from Nango's **Stripe App (Sandbox)**
      provider using the live External Test client ID and matching live secret.
- [ ] Copy the value immediately after `/oauth/v2/` in Stripe's External Test
      links. This is the `chnlink_...` App Domain.
- [ ] Set `NANGO_STRIPE_SANDBOX_APP_DOMAIN` and
      `NANGO_STRIPE_LIVE_APP_DOMAIN` on the control plane to the corresponding
      App Domain values.
- [ ] Set `NANGO_STRIPE_LIVE_INTEGRATION_ID` to
      `stripe-app-sandbox-external-live`.
- [ ] Set `NANGO_STRIPE_WEBHOOK_URL` on the control plane to the public owner
      endpoint, for example
      `https://app.example.com/api/v1/stripe/nango/webhook`. For local testing,
      use a public HTTPS tunnel rather than a localhost URL.
- [ ] After Stripe publishes the app, create or enable `stripe-app`, change
      `NANGO_STRIPE_LIVE_INTEGRATION_ID` to `stripe-app`, and remove
      `NANGO_STRIPE_LIVE_APP_DOMAIN`. Existing connections retain their stored
      provider-config key.
- [ ] Give the control plane and Workflows API keys with the Nango permissions
      required for Connect Sessions, connection access, and proxy requests.
- [ ] Subscribe to Nango authorization lifecycle callbacks.
- [ ] Copy the Nango environment secret to `NANGO_SECRET_KEY` on the control
      plane and Workflows.
- [ ] Copy the webhook signing secret to `NANGO_WEBHOOK_SECRET` on the control
      plane.

Configure a Stripe-hosted Offer in the owner dashboard:

- [ ] Open **Home** after creating or selecting the Clerk organisation.
- [ ] In the required setup dialog, choose **Test data** and press
      **Connect test Stripe**.
- [ ] Finish the Stripe App install and confirm the verified account name.
- [ ] Keep Home open while the initial Product and Price import completes
      automatically.
- [ ] Press **Create your first offer** when the
      Account, Catalog, and First offer rail is ready.
- [ ] In **Product**, select an imported Product and Price. The active account,
      Offer name, currency, cadence, and immutable list amount are filled
      automatically.
- [ ] Add any other Products. Later Prices are limited to the first selection's
      currency and cadence.
- [ ] In **Offer details**, confirm the derived fields and keep **Stripe
      Checkout** selected.
- [ ] Add exact HTTPS success and cancel URLs controlled by the merchant.
- [ ] Set quantity and negotiation bounds, then activate the Offer.

Do not configure a payment webhook for Lets Haggle. The merchant configures its
own Checkout, payment, subscription, refund, dispute, receipt, and fulfilment
webhooks. Lets Haggle receives only Nango's signed authorization lifecycle
callback and records only Checkout preparation or attention.

An offer using `merchant_managed` does not use Stripe at handoff. The current
owner onboarding still completes the organisation-wide Stripe connection before
creating Offers so the product has one clear first-run path. The merchant
retrieves the accepted agreement through the authenticated agreement endpoint and
constructs its own payment flow.

Stripe references:

- [Nango Stripe App integration](https://nango.dev/docs/integrations/all/stripe-app)
- [Stripe App OAuth](https://docs.stripe.com/stripe-apps/api-authentication/oauth)
- [Stripe App permissions](https://docs.stripe.com/stripe-apps/reference/permissions)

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
- [ ] Confirm the owner inbox updates without sending an owner email.
- [ ] Submit a customer counter and confirm one owner notification arrives.
- [ ] Continue exchanging counterproposals from both browsers.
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

- [x] Explicit Stripe sandbox and live connection separation in Organisation,
      Offer, and Session state.
- [x] Self-serve Stripe App OAuth authorization through Nango.
- [x] Authorization failure, reconnect, and account-mismatch handling.
- [x] Product and Price import with explicit owner refresh.
- [x] Production Clerk domain support in the web content security policy.
- [ ] A production secret-rotation and merchant-key lifecycle.
- [ ] A completed Stripe test-mode idempotency exercise.
- [ ] Stripe App review and production OAuth credentials.
