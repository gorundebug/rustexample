# Task: `CountOrderProcessed`

> Rules: [`spec/rules.md`](../../rules.md)

Paths and commands below are relative to the generated project root.

| Field | Value |
|-------|-------|
| Language | `Rust` |
| Kind | `process` |
| File | `analyticsservice/src/internal/functions/analytics/count_order_processed.rs` |
| Service | `Analytics Service` |


## Behaviour

Count successful and unsuccessful order result events once per event ID in a bounded window of the last 65536 distinct IDs per service instance, then return every event unchanged for acknowledgement.
This is local observability state; restart, rebalance to another instance or eviction may allow recounting.





## Stream types
- Input: `OrderProcessed` — `model_rust/src/types/order_processed.rs`
- Output: `OrderProcessed` — `model_rust/src/types/order_processed.rs`

## Checklist

- [x] Read `servicegen://semantics/operator-selection` for the `process` task before implementation
- [x] Read [`spec/rules.md`](../../rules.md), especially the `Rust` section
- [x] Open `analyticsservice/src/internal/functions/analytics/count_order_processed.rs` and preserve its generated contract
- [x] Inspect input type `OrderProcessed` in `model_rust/src/types/order_processed.rs`
- [x] Inspect output type `OrderProcessed` in `model_rust/src/types/order_processed.rs`
- [x] Implement the Rust function without changing its generated trait contract
- [x] Preserve `MessageContext` and await collector, sender and result operations
- [x] Add meaningful `#[cfg(test)]` coverage in the user-owned function module
- [x] Run `cargo test --workspace --all-targets`
- [x] Re-read this checklist
- [x] Answer the current review units via `make architecture-check ARCHITECTURE_CHECK_ARGS="--review-queue --task analyticsservice/rust/analytics/CountOrderProcessed/operator"` and record answers through the checker (task ledger `review-analytics.CountOrderProcessed.md`, model ledgers per subject)
- [x] Append to `spec/progress.md`: `- [x] analyticsservice/analytics/task-analytics.CountOrderProcessed.md — CountOrderProcessed — Rust — done`