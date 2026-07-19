# Merchant demo page

A zero-build static page for presenting one service package and opening the Lets
Haggle widget from a merchant-owned button.

## Configure it

Edit [`config.js`](config.js). It contains:

- merchant name, contact details, availability, and location;
- headline and supporting copy;
- package features and their displayed prices;
- currency, cadence, negotiable terms, and the listed-price link;
- the Lets Haggle widget endpoint and active Offer ID.

Prices use normal currency units. For example, `4800` displays as `£4,800`.
Set `offer.total` to `null` to sum the configured line items automatically.

The page prices are display copy only. The active offer held by Lets Haggle is
the authority for allowed changes, agreement totals, and Checkout.

## Connect the widget

Set these two values in `config.js`:

```js
widget: {
  endpoint: "https://your-widget.example.com",
  offerId: "ofr_live…",
  buttonLabel: "Haggle this package",
}
```

The page lazy-loads `v1/embed.js` when the customer clicks the button and opens
the widget without its built-in floating launcher.

Add the page's exact deployed origin, such as `https://studio.example`, to the
offer's allowed origins in Lets Haggle. The widget will reject requests from an
origin that is not explicitly allowed.

## Preview it

From the repository root:

```sh
npx wrangler pages dev examples/merchant-demo --port 4173
```

Then open `http://localhost:4173`.

## Deploy it

Upload the contents of this directory to any static host. There is no build
command and no server-side code. For services that ask for an output directory,
use:

```text
examples/merchant-demo
```

After deployment, add the final production origin to the offer's allowed-origin
list before testing the Haggle button.
