# Review: AnalyticsPaymentsSource

| Field | Value |
|-------|-------|
| Task | `task-endpoint.AnalyticsPaymentsSource.md` |
| Subject | `analyticsservice/src/internal/functions/endpoint/analytics_payments_source.rs` |
| Identity | `analyticsservice/rust/endpoint/AnalyticsPaymentsSource/source` |

- [x] SA-MAKER-003 — ok — `analyticsservice/src/internal/functions/endpoint/analytics_payments_source.rs:93` "pub async fn make_analytics_payments_source(" / `analyticsservice/src/internal/functions/endpoint/analytics_payments_source.rs:91` "pub struct AnalyticsPaymentsSourceDependencies {}" / `analyticsservice/src/internal/functions/endpoint/analytics_payments_source.rs:99` "Ok(AnalyticsPaymentsSource)" — `subject:af5b3d48681a rule:fa40bcf4242b`
- [x] SA-MAKER-005 — ok — `analyticsservice/src/internal/functions/endpoint/analytics_payments_source.rs:93` "pub async fn make_analytics_payments_source(" / `analyticsservice/src/internal/app/makers.generated.rs:326` "make_analytics_payments_source(context, config, environment, None).await" — `subject:af5b3d48681a rule:dbc8eaff63e2`
- [x] SA-TASK-006 — ok — `analyticsservice/src/internal/functions/endpoint/analytics_payments_source.rs:33` "value: 20," / `analyticsservice/src/internal/functions/endpoint/analytics_payments_source.rs:38` "value: 2," — "Nothing described is missing: both events have the described keys and values." — `subject:84123a050e69 rule:c2d8f85e0cd8`
