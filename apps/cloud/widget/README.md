# Lets Haggle widget

The embeddable customer negotiation flow. It builds three browser assets into
`dist/v1/`:

- `embed.js` is the small loader and launcher.
- `app-[hash].js` is the lazy-loaded negotiation desk.
- `resume.js` restores a customer from a single-use return link.

## Embed snippet

```html
<script
  defer
  src="https://haggle.example/v1/embed.js"
  data-lh-offer="ofr_live…"
></script>
```

`data-lh-endpoint` can override the script origin, `data-lh-position` accepts
`br`, `bl`, `tr`, or `tl`, and `data-lh-auto="false"` disables automatic boot.
Manual boot uses `window.LetsHaggle.init({ offerId })`.

## Commands

```sh
npm run dev --workspace=lets-haggle-widget
npm run typecheck --workspace=lets-haggle-widget
npm run test --workspace=lets-haggle-widget
npm run build --workspace=lets-haggle-widget
```

The local command builds the browser assets and serves the deterministic demo
harness on `http://localhost:8788`.
