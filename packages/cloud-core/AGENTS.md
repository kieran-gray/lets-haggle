# AGENTS.md: Lets Haggle cloud contracts

This platform-neutral Rust crate defines the Serde wire vocabulary shared by the
control plane and Workflows: Offer, SessionRequest, HaggleSession, agreement,
notification, and commerce contracts.

## Commands

- Build: `cargo build -p lets-haggle-cloud-core`
- Test: `cargo test -p lets-haggle-cloud-core`
- Lint: `cargo clippy -p lets-haggle-cloud-core --target wasm32-unknown-unknown -- -D warnings`

## Rules

- Keep aggregates, event sourcing, Worker bindings, and side effects out of this crate.
- Tagged command and query enum names are browser-to-Worker wire contracts.
- Routing metadata must identify Organisation or Session explicitly.
- Prefer required wire fields over `#[serde(default)]` for negotiation semantics.
- Money is checked integer minor units and accepted agreements are immutable.
