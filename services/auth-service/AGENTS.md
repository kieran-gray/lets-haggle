# AGENTS.md: Lets Haggle auth service

This stateless Rust Cloudflare Worker verifies Clerk RS256 tokens for the control
plane. It does not implement sign-up, login, token issuance, or user storage.

## Commands

- Build WASM: `npm run build`
- Native unit tests: `npm run test:unit`
- Worker integration tests: `npm run test -- --run`
- Lint: `npm run lint`

## Rules

- The only claims extractor and configured issuer is Clerk.
- JWKS are cached in `LETS_HAGGLE_AUTH_JWKS_CACHE`.
- Verification covers issuer, signature, time constraints, audience when present,
  and the caller's allowed issuer list.
- `build/` is generated.
