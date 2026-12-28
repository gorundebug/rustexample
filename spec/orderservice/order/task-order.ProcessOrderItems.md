# Task: `ProcessOrderItems`

> Rules: [`spec/rules.md`](../../rules.md)

Paths and commands below are relative to the generated project root.

| Field | Value |
|-------|-------|
| Language | `Rust` |
| Kind | `flatMap` |
| File | `orderservice/src/internal/functions/order/process_order_items.rs` |
| Service | `Order Service` |


## Behaviour

Emit every order item independently for inventory processing.
Preserve each item's data and assign the parent order ID.





## Stream types
- Input: `Order` — `orderservice/src/internal/types/order.rs`
- Output: `OrderItem` — `model_rust/src/types/order_item.rs`

## Checklist

- [x] Read `servicegen://semantics/operator-selection` for the `flatMap` task before implementation
- [x] Read [`spec/rules.md`](../../rules.md), especially the `Rust` section
- [x] Open `orderservice/src/internal/functions/order/process_order_items.rs` and preserve its generated contract
- [x] Inspect input type `Order` in `orderservice/src/internal/types/order.rs`
- [x] Inspect output type `OrderItem` in `model_rust/src/types/order_item.rs`
- [x] Implement the Rust function without changing its generated trait contract
- [x] Preserve `MessageContext` and await collector, sender and result operations
- [x] Add meaningful `#[cfg(test)]` coverage in the user-owned function module
- [x] Run `make test`
- [x] Find the existing tests of this function and of the code you change; update those whose behaviour changed and delete those of removed behaviour
- [x] Implement meaningful assertions for this function in an existing test file that fits, or in a new one
- [x] If the function works with a database, broker, storage or another service, cover that with an integration test and run `make integration-test`
- [x] Re-read this checklist
- [x] Answer the current review units via `make architecture-check ARCHITECTURE_CHECK_ARGS="--review-queue --task orderservice/rust/order/ProcessOrderItems/operator"` and record answers through the checker (task ledger `review-order.ProcessOrderItems.md`, model ledgers per subject)
- [x] Append to `spec/progress.md`: `- [x] orderservice/order/task-order.ProcessOrderItems.md — ProcessOrderItems — Rust — done`