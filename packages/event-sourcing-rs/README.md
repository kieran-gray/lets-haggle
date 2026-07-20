# Lets Haggle event-sourcing kernel

Wasm-compatible aggregate, event-store, cache, and synchronous projection
primitives for the Lets Haggle control plane.

## Execution contract

The kernel is designed for a single-writer Cloudflare Durable Object. A command
must load, decide, and save without awaiting external I/O between those steps.
Durable Object serialization provides command ordering, while domain versions
reject stale user intent. The event store therefore has no optimistic-concurrency
check and must not be reused behind concurrent writers without adding one.

Repositories append every event from one command through `append_batch`. Event
store implementations must commit that batch atomically. The SQLite Durable
Object adapter uses one `INSERT` statement for the complete batch.

Aggregate decision and replay do not require aggregate-state serialization.
Serde bounds belong to cache and snapshot repository implementations.
