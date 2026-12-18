# Task 14/26: `SubstreamAnalyticsResultSink`

> Rules: [`spec/rules.md`](../rules.md)

Paths and commands below are relative to the generated project root.

| Field | Value |
|-------|-------|
| Language | `Rust` |
| Kind | `custom-sink` |
| File | `analyticsservice/src/internal/functions/endpoint/substream_analytics_result_sink.rs` |
| Service | `Analytics Service` |


## Behaviour

Validate the result returned by the service-local SubStream example.




## Stream types
- Input: `AnalyticsResult` — `analyticsservice/src/internal/types/analytics_result.rs`
- Output: `AnalyticsResult` — `analyticsservice/src/internal/types/analytics_result.rs`

## Checklist

- [x] Read [`spec/rules.md`](../rules.md), especially the `Rust` section
- [x] Open `analyticsservice/src/internal/functions/endpoint/substream_analytics_result_sink.rs` and preserve its generated contract
- [x] Inspect input type `AnalyticsResult` in `analyticsservice/src/internal/types/analytics_result.rs`
- [x] Inspect output type `AnalyticsResult` in `analyticsservice/src/internal/types/analytics_result.rs`
- [x] Implement the Rust function without changing its generated trait contract
- [x] Preserve `MessageContext` and await collector, sender and result operations
- [x] Add meaningful `#[cfg(test)]` coverage in the user-owned function module
- [x] Run `cargo test --workspace --all-targets`
- [x] Re-read this checklist
- [x] Append to `spec/progress.md`: `- [x] analyticsservice/task14.md — SubstreamAnalyticsResultSink — Rust — done`