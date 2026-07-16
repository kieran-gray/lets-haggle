# AGENTS.md: Lets Haggle event-sourcing kernel

This wasm-compatible Rust crate provides the single-threaded event-sourcing
primitives used by the control-plane Durable Objects.

## Commands

- Build: `cargo build -p lets-haggle-event-sourcing-rs`
- Test: `cargo test -p lets-haggle-event-sourcing-rs`
- Lint: `cargo clippy -p lets-haggle-event-sourcing-rs --target wasm32-unknown-unknown -- -D warnings`

## Rules

- Aggregate loads return `Option`; creating commands carry their own identity.
- Aggregate IDs are globally unique across types and use namespaced UUIDv5 helpers.
- Durable Objects serialize writes. The event store itself has no optimistic
  concurrency check.
- Sync projectors and checkpoints are pull driven by the Durable Object alarm.
- Process managers live in the control plane, not this crate.
