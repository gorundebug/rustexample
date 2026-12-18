# Task 7/8: `MapToOrderProcessed`

> Rules: [`spec/rules.md`](../rules.md)

Paths and commands below are relative to the generated project root.

| Field | Value |
|-------|-------|
| Language | `Rust` |
| Kind | `map` |
| File | `orderservice/src/internal/functions/order/map_to_order_processed.rs` |
| Service | `Order Service` |


## Behaviour

Create an OrderProcessed event from the final order state.
Preserve the order ID, status, and processing time. Count all item results and reserved items; for unsuccessful orders use the final status as the failure reason.





## Stream types
- Input: `OrderState` — `orderservice/src/internal/types/order_state.rs`
- Output: `OrderProcessed` — `model_rust/src/types/order_processed.rs`

## Checklist

- [x] Read [`spec/rules.md`](../rules.md), especially the `Rust` section
- [x] Open `orderservice/src/internal/functions/order/map_to_order_processed.rs` and preserve its generated contract
- [x] Inspect input type `OrderState` in `orderservice/src/internal/types/order_state.rs`
- [x] Inspect output type `OrderProcessed` in `model_rust/src/types/order_processed.rs`
- [x] Implement the Rust function without changing its generated trait contract
- [x] Preserve `MessageContext` and await collector, sender and result operations
- [x] Add meaningful `#[cfg(test)]` coverage in the user-owned function module
- [x] Run `cargo test --workspace --all-targets`
- [x] Re-read this checklist
- [x] Append to `spec/progress.md`: `- [x] orderservice/task7.md — MapToOrderProcessed — Rust — done`