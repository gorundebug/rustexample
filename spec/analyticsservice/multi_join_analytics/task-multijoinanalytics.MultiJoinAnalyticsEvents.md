# Task: `MultiJoinAnalyticsEvents`

> Rules: [`spec/rules.md`](../../rules.md)

Paths and commands below are relative to the generated project root.

| Field | Value |
|-------|-------|
| Language | `Rust` |
| Kind | `multiJoin` |
| File | `analyticsservice/src/internal/functions/multijoinanalytics/multi_join_analytics_events.rs` |
| Service | `Analytics Service` |


## Behaviour

Combine matching order, payment, and shipment analytics events.




## Stream types
- Input: `AnalyticsEvent` — `analyticsservice/src/internal/types/analytics_event.rs`
- Output: `AnalyticsResult` — `analyticsservice/src/internal/types/analytics_result.rs`
- Key: `AnalyticsKey` — `analyticsservice/src/internal/types/analytics_key.generated.rs`

## Checklist

- [x] Read `servicegen://semantics/operator-selection` for the `multiJoin` task before implementation
- [x] Read [`spec/rules.md`](../../rules.md), especially the `Rust` section
- [x] Open `analyticsservice/src/internal/functions/multijoinanalytics/multi_join_analytics_events.rs` and preserve its generated contract
- [x] Inspect input type `AnalyticsEvent` in `analyticsservice/src/internal/types/analytics_event.rs`
- [x] Inspect output type `AnalyticsResult` in `analyticsservice/src/internal/types/analytics_result.rs`
- [x] Implement the Rust function without changing its generated trait contract
- [x] Preserve `MessageContext` and await collector, sender and result operations
- [x] Add meaningful `#[cfg(test)]` coverage in the user-owned function module
- [x] Run `cargo test --workspace --all-targets`
- [x] Re-read this checklist
- [x] Answer the current review units via `make architecture-check ARCHITECTURE_CHECK_ARGS="--review-queue --task analyticsservice/rust/multijoinanalytics/MultiJoinAnalyticsEvents/operator"` and record answers through the checker (task ledger `review-multijoinanalytics.MultiJoinAnalyticsEvents.md`, model ledgers per subject)
- [x] Append to `spec/progress.md`: `- [x] analyticsservice/multi_join_analytics/task-multijoinanalytics.MultiJoinAnalyticsEvents.md — MultiJoinAnalyticsEvents — Rust — done`