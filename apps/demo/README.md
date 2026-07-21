# Northline Studio demo

A standalone static merchant page for testing the deployed Lets Haggle widget.
It deploys to `https://demo.lets-haggle.com` and has no backend or build step.

## Configure the offer

Set the three active production Offer IDs in the `letsHaggleOfferIds` block at
the top of `public/config.js`. The widget loader is already installed once in
`public/index.html`; do not add one script per Offer. The plan copy, line items,
and display prices are already aligned with the local Northline demo.

Replace only these placeholder values and keep the rest of each Offer object
intact:

- `YOUR_PROJECT_SPRINT_OFFER_ID`
- `YOUR_CAMPAIGN_SYSTEM_OFFER_ID`
- `YOUR_ANNUAL_PARTNERSHIP_OFFER_ID`

Selecting a plan changes both its manifest and the Offer opened by the widget.

Add `https://demo.lets-haggle.com` to all three Offers' allowed origins. Each
Offer is authoritative for negotiable values, agreement totals, and Checkout.

Use these merchant return URLs in the Offer:

- success: `https://demo.lets-haggle.com/checkout/success`
- failure or cancel: `https://demo.lets-haggle.com/checkout/failure`

Use `https://demo.lets-haggle.com/terms` as the test terms URL for all three
Offers.

The success route does not treat a browser redirect as proof of payment. Stripe
webhooks and receipts remain authoritative for payment state.

## Run locally

From the repository root:

```sh
npm run dev:demo-site
```

Open `http://localhost:4173`. Add that exact origin to the Offer before testing
the widget locally.

## Deploy

After the domain and Cloudflare hosting resources are ready:

```sh
npm run deploy --workspace=@lets-haggle/demo
```

This command creates or updates the `lets-haggle-demo` Worker and its custom
domain. Do not deploy it until the Offer ID and allowed origins are configured.
