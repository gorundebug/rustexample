# Task: `MapToOrderState`

> Rules: [`spec/rules.md`](../../rules.md)

Paths and commands below are relative to the generated project root.

| Field | Value |
|-------|-------|
| Language | `Rust` |
| Kind | `map` |
| File | `orderservice/src/internal/functions/order/map_to_order_state.rs` |
| Service | `Order Service` |


## Behaviour

Produce a TIMED_OUT order result that preserves the order ID and submitted total.
Do not add item results at this stage; results received before the timeout are included in the final response.





## Stream types
- Input: `Order` — `orderservice/src/internal/types/order.rs`
- Output: `OrderState` — `orderservice/src/internal/types/order_state.rs`

## Checklist

- [x] Read `servicegen://semantics/operator-selection` for the `map` task before implementation
- [x] Read [`spec/rules.md`](../../rules.md), especially the `Rust` section
- [x] Open `orderservice/src/internal/functions/order/map_to_order_state.rs` and preserve its generated contract
- [x] Inspect input type `Order` in `orderservice/src/internal/types/order.rs`
- [x] Inspect output type `OrderState` in `orderservice/src/internal/types/order_state.rs`
- [x] Implement the Rust function without changing its generated trait contract
- [x] Preserve `MessageContext` and await collector, sender and result operations
- [x] Add meaningful `#[cfg(test)]` coverage in the user-owned function module
- [x] Run `cargo test --workspace --all-targets`
- [x] Re-read this checklist
- [x] Answer the current review units via `make architecture-check ARCHITECTURE_CHECK_ARGS="--review-queue --task orderservice/rust/order/MapToOrderState/operator"` and record answers through the checker (task ledger `review-order.MapToOrderState.md`, model ledgers per subject)
- [x] Append to `spec/progress.md`: `- [x] orderservice/order/task-order.MapToOrderState.md — MapToOrderState — Rust — done`