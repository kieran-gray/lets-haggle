# Lets Haggle control plane

The Rust Cloudflare Worker that hosts Organisation and HaggleSession Durable
Objects and serves owner, widget gateway, agreement, and realtime routes.

```sh
npm run build --workspace=apps/cloud/worker
npm run test:unit --workspace=apps/cloud/worker
npm run test --workspace=apps/cloud/worker -- --run
```
