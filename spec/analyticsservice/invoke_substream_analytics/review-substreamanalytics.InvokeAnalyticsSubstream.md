# Review: InvokeAnalyticsSubstream

| Field | Value |
|-------|-------|
| Task | `task-substreamanalytics.InvokeAnalyticsSubstream.md` |
| Subject | `analyticsservice/src/internal/functions/substreamanalytics/invoke_analytics_substream.rs` |
| Identity | `analyticsservice/rust/substreamanalytics/InvokeAnalyticsSubstream/operator` |

- [x] SA-MAKER-003 — ok — `analyticsservice/src/internal/functions/substreamanalytics/invoke_analytics_substream.rs:69` "pub async fn make_invoke_analytics_substream(" / `analyticsservice/src/internal/functions/substreamanalytics/invoke_analytics_substream.rs:75` "let dependencies = dependencies.ok_or_else(||" / `analyticsservice/src/internal/app/service.rs:37` "analyze_analytics_substream: substream.clone()," / `analyticsservice/src/internal/app/service.rs:39` "Box::pin(make_invoke_analytics_substream(context, config, environment, Some(dependencies)))" — `subject:503c9589fa4e rule:fa40bcf4242b`
- [x] SA-MAKER-005 — ok — `analyticsservice/src/internal/functions/substreamanalytics/invoke_analytics_substream.rs:69` "pub async fn make_invoke_analytics_substream(" / `analyticsservice/src/internal/app/service.rs:37` "analyze_analytics_substream: substream.clone()," / `analyticsservice/src/internal/app/service.rs:39` "Box::pin(make_invoke_analytics_substream(context, config, environment, Some(dependencies)))" — `subject:503c9589fa4e rule:dbc8eaff63e2`
- [x] SA-MAKER-006 — ok — `analyticsservice/src/internal/functions/substreamanalytics/invoke_analytics_substream.rs:20` "pub fn new(substream: Arc<dyn CallableSubStream<AnalyticsEvent, AnalyticsResult>>) -> Self {" / `analyticsservice/src/internal/functions/substreamanalytics/invoke_analytics_substream.rs:80` "Ok(InvokeAnalyticsSubstream::new(dependencies.analyze_analytics_substream))" — `subject:cc909e6800d1 rule:e85c1d6f67d0`
