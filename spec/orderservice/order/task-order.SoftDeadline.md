# Task: `SoftDeadline`

> Rules: [`spec/rules.md`](../../rules.md)

Paths and commands below are relative to the generated project root.

| Field | Value |
|-------|-------|
| Language | `Rust` |
| Kind | `delay` |
| File | `orderservice/src/internal/functions/order/soft_deadline.rs` |
| Service | `Order Service` |


## Behaviour

Trigger the timeout branch shortly before the request deadline, leaving the configured duration to assemble a response.
When no request deadline exists, use the configured duration itself. Never wait past an existing deadline.





## Stream types
- Input: `Order` — `orderservice/src/internal/types/order.rs`
- Output: `Order` — `orderservice/src/internal/types/order.rs`

## Checklist

- [x] Read `servicegen://semantics/operator-selection` for the `delay` task before implementation
- [x] Read [`spec/rules.md`](../../rules.md), especially the `Rust` section
- [x] Open `orderservice/src/internal/functions/order/soft_deadline.rs` and preserve its generated contract
- [x] Inspect input type `Order` in `orderservice/src/internal/types/order.rs`
- [x] Inspect output type `Order` in `orderservice/src/internal/types/order.rs`
- [x] Implement the Rust function without changing its generated trait contract
- [x] Preserve `MessageContext` and await collector, sender and result operations
- [x] Add meaningful `#[cfg(test)]` coverage in the user-owned function module
- [x] Run `make test`
- [x] Find the existing tests of this function and of the code you change; update those whose behaviour changed and delete those of removed behaviour
- [x] Implement meaningful assertions for this function in an existing test file that fits, or in a new one
- [x] If the function works with a database, broker, storage or another service, cover that with an integration test and run `make integration-test`
- [x] Re-read this checklist
- [x] Answer the current review units via `make architecture-check ARCHITECTURE_CHECK_ARGS="--review-queue --task orderservice/rust/order/SoftDeadline/operator"` and record answers through the checker (task ledger `review-order.SoftDeadline.md`, model ledgers per subject)
- [x] Append to `spec/progress.md`: `- [x] orderservice/order/task-order.SoftDeadline.md — SoftDeadline — Rust — done`