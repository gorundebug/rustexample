# Task 2/8: `ProcessOrderItems`

> Rules: [`spec/rules.md`](../rules.md)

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

- [x] Read [`spec/rules.md`](../rules.md), especially the `Rust` section
- [x] Open `orderservice/src/internal/functions/order/process_order_items.rs` and preserve its generated contract
- [x] Inspect input type `Order` in `orderservice/src/internal/types/order.rs`
- [x] Inspect output type `OrderItem` in `model_rust/src/types/order_item.rs`
- [x] Implement the Rust function without changing its generated trait contract
- [x] Preserve `MessageContext` and await collector, sender and result operations
- [x] Add meaningful `#[cfg(test)]` coverage in the user-owned function module
- [x] Run `cargo test --workspace --all-targets`
- [x] Re-read this checklist
- [x] Append to `spec/progress.md`: `- [x] orderservice/task2.md — ProcessOrderItems — Rust — done`