# Task: `MapOrderItemResultToOrderState`

> Rules: [`spec/rules.md`](../../rules.md)

Paths and commands below are relative to the generated project root.

| Field | Value |
|-------|-------|
| Language | `Rust` |
| Kind | `map` |
| File | `orderservice/src/internal/functions/order/map_order_item_result_to_order_state.rs` |
| Service | `Order Service` |


## Behaviour

Produce an order result containing one inventory result and preserving its order ID.
Mark it CONFIRMED when the item was reserved; otherwise mark it PARTIALLY_CONFIRMED.
Record the time when this result is produced.





## Stream types
- Input: `OrderItemResult` — `model_rust/src/types/order_item_result.rs`
- Output: `OrderState` — `orderservice/src/internal/types/order_state.rs`

## Checklist

- [x] Read `servicegen://semantics/operator-selection` for the `map` task before implementation
- [x] Read [`spec/rules.md`](../../rules.md), especially the `Rust` section
- [x] Open `orderservice/src/internal/functions/order/map_order_item_result_to_order_state.rs` and preserve its generated contract
- [x] Inspect input type `OrderItemResult` in `model_rust/src/types/order_item_result.rs`
- [x] Inspect output type `OrderState` in `orderservice/src/internal/types/order_state.rs`
- [x] Implement the Rust function without changing its generated trait contract
- [x] Preserve `MessageContext` and await collector, sender and result operations
- [x] Add meaningful `#[cfg(test)]` coverage in the user-owned function module
- [x] Run `make test`
- [x] Find the existing tests of this function and of the code you change; update those whose behaviour changed and delete those of removed behaviour
- [x] Implement meaningful assertions for this function in an existing test file that fits, or in a new one
- [x] If the function works with a database, broker, storage or another service, cover that with an integration test and run `make integration-test`
- [x] Re-read this checklist
- [x] Answer the current review units via `make architecture-check ARCHITECTURE_CHECK_ARGS="--review-queue --task orderservice/rust/order/MapOrderItemResultToOrderState/operator"` and record answers through the checker (task ledger `review-order.MapOrderItemResultToOrderState.md`, model ledgers per subject)
- [x] Append to `spec/progress.md`: `- [x] orderservice/order/task-order.MapOrderItemResultToOrderState.md — MapOrderItemResultToOrderState — Rust — done`