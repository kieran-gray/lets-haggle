# AGENTS.md: shared Worker utilities

This Rust crate contains common Cloudflare Worker plumbing used by Lets Haggle:
CORS and config helpers, Clerk authentication types, KV JWKS caching, Durable
Object CQRS clients, D1 conversion helpers, and the focused Stripe Checkout
client.

## Commands

- Build: `cargo build -p lets-haggle-workers-shared`
- Test: `cargo test -p lets-haggle-workers-shared`
- Lint: `cargo clippy -p lets-haggle-workers-shared --target wasm32-unknown-unknown -- -D warnings`

## Rules

- Client traits remain compatible with workerd's single-threaded runtime.
- `DoNamespace` has only Organisation and Session targets.
- The Stripe client creates connected-account Checkout with inline price data. It
  does not process webhooks or own payment state.
- Auth issuer support is Clerk only.
- An empty CORS allowlist is permissive, so production callers must require a
  non-empty configured allowlist before constructing `CorsContext`.
