# Task: `AnalyticsScheduleSource`

> Rules: [`spec/rules.md`](../../rules.md)

Paths and commands below are relative to the generated project root.

| Field | Value |
|-------|-------|
| Language | `Rust` |
| Kind | `schedule-source` |
| File | `analyticsservice/src/internal/functions/cron/analytics_schedule_source.rs` |
| Service | `Analytics Service` |


## Behaviour

Create an analytics job message for the local scheduled firing: the word analytics, the schedule ID and the trigger ID, joined by colons.





## Stream types
- Emits into graph: `AutomationJob` — `model_rust/src/types/automation_job.generated.rs`

## Checklist

- [x] Read `servicegen://semantics/local-scheduling` for the `schedule-source` task before implementation
- [x] Read [`spec/rules.md`](../../rules.md), especially the `Rust` section
- [x] Open `analyticsservice/src/internal/functions/cron/analytics_schedule_source.rs` and preserve its generated contract
- [x] Inspect emitted message type `AutomationJob` in `model_rust/src/types/automation_job.generated.rs`
- [x] Implement the Rust function without changing its generated trait contract
- [x] Preserve `MessageContext` and await collector, sender and result operations
- [x] Add meaningful `#[cfg(test)]` coverage in the user-owned function module
- [x] Run `make test`
- [x] Find the existing tests of this function and of the code you change; update those whose behaviour changed and delete those of removed behaviour
- [x] Implement meaningful assertions for this function in an existing test file that fits, or in a new one
- [x] If the function works with a database, broker, storage or another service, cover that with an integration test and run `make integration-test`
- [x] Re-read this checklist
- [x] Answer the current review units via `make architecture-check ARCHITECTURE_CHECK_ARGS="--review-queue --task analyticsservice/rust/cron/AnalyticsScheduleSource/source"` and record answers through the checker (task ledger `review-cron.AnalyticsScheduleSource.md`, model ledgers per subject)
- [x] Append to `spec/progress.md`: `- [x] analyticsservice/analytics_schedule/task-cron.AnalyticsScheduleSource.md — AnalyticsScheduleSource — Rust — done`