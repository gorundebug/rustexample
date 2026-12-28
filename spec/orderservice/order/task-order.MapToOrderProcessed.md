# Task: `MapToOrderProcessed`

> Rules: [`spec/rules.md`](../../rules.md)

Paths and commands below are relative to the generated project root.

| Field | Value |
|-------|-------|
| Language | `Rust` |
| Kind | `map` |
| File | `orderservice/src/internal/functions/order/map_to_order_processed.rs` |
| Service | `Order Service` |


## Behaviour

Create an OrderProcessed event from each order result or timeout.
Give each result a deterministic event ID derived from the order ID, result kind and sorted item IDs. The same logical result retains its identity on replay.
Preserve the order ID, status, and processing time. Count all item results and reserved items; for unsuccessful orders use the final status as the failure reason.





## Stream types
- Input: `OrderState` — `orderservice/src/internal/types/order_state.rs`
- Output: `OrderProcessed` — `model_rust/src/types/order_processed.rs`

## Checklist

- [x] Read `servicegen://semantics/operator-selection` for the `map` task before implementation
- [x] Read [`spec/rules.md`](../../rules.md), especially the `Rust` section
- [x] Open `orderservice/src/internal/functions/order/map_to_order_processed.rs` and preserve its generated contract
- [x] Inspect input type `OrderState` in `orderservice/src/internal/types/order_state.rs`
- [x] Inspect output type `OrderProcessed` in `model_rust/src/types/order_processed.rs`
- [x] Implement the Rust function without changing its generated trait contract
- [x] Preserve `MessageContext` and await collector, sender and result operations
- [x] Add meaningful `#[cfg(test)]` coverage in the user-owned function module
- [x] Run `make test`
- [x] Find the existing tests of this function and of the code you change; update those whose behaviour changed and delete those of removed behaviour
- [x] Implement meaningful assertions for this function in an existing test file that fits, or in a new one
- [x] If the function works with a database, broker, storage or another service, cover that with an integration test and run `make integration-test`
- [x] Re-read this checklist
- [x] Answer the current review units via `make architecture-check ARCHITECTURE_CHECK_ARGS="--review-queue --task orderservice/rust/order/MapToOrderProcessed/operator"` and record answers through the checker (task ledger `review-order.MapToOrderProcessed.md`, model ledgers per subject)
- [x] Append to `spec/progress.md`: `- [x] orderservice/order/task-order.MapToOrderProcessed.md — MapToOrderProcessed — Rust — done`