# Task: `KeyShipmentsForMultiJoin`

> Rules: [`spec/rules.md`](../../rules.md)

Paths and commands below are relative to the generated project root.

| Field | Value |
|-------|-------|
| Language | `Rust` |
| Kind | `keyBy` |
| File | `analyticsservice/src/internal/functions/multijoinanalytics/key_shipments_for_multi_join.rs` |
| Service | `Analytics Service` |


## Behaviour

Key the shipment analytics event for the multi-way join.




## Stream types
- Input: `AnalyticsEvent` — `analyticsservice/src/internal/types/analytics_event.rs`
- Output: `AnalyticsEvent` — `analyticsservice/src/internal/types/analytics_event.rs`
- Key: `AnalyticsKey` — `analyticsservice/src/internal/types/analytics_key.generated.rs`

## Checklist

- [x] Read `servicegen://semantics/operator-selection` for the `keyBy` task before implementation
- [x] Read [`spec/rules.md`](../../rules.md), especially the `Rust` section
- [x] Open `analyticsservice/src/internal/functions/multijoinanalytics/key_shipments_for_multi_join.rs` and preserve its generated contract
- [x] Inspect input type `AnalyticsEvent` in `analyticsservice/src/internal/types/analytics_event.rs`
- [x] Inspect output type `AnalyticsEvent` in `analyticsservice/src/internal/types/analytics_event.rs`
- [x] Implement the Rust function without changing its generated trait contract
- [x] Preserve `MessageContext` and await collector, sender and result operations
- [x] Add meaningful `#[cfg(test)]` coverage in the user-owned function module
- [x] Run `make test`
- [x] Find the existing tests of this function and of the code you change; update those whose behaviour changed and delete those of removed behaviour
- [x] Implement meaningful assertions for this function in an existing test file that fits, or in a new one
- [x] If the function works with a database, broker, storage or another service, cover that with an integration test and run `make integration-test`
- [x] Re-read this checklist
- [x] Answer the current review units via `make architecture-check ARCHITECTURE_CHECK_ARGS="--review-queue --task analyticsservice/rust/multijoinanalytics/KeyShipmentsForMultiJoin/operator"` and record answers through the checker (task ledger `review-multijoinanalytics.KeyShipmentsForMultiJoin.md`, model ledgers per subject)
- [x] Append to `spec/progress.md`: `- [x] analyticsservice/multi_join_analytics/task-multijoinanalytics.KeyShipmentsForMultiJoin.md — KeyShipmentsForMultiJoin — Rust — done`