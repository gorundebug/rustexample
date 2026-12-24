# Review: review

- [x] SA-GRAPH-002 — `analyticsService/analytics` — ok — `graph/example.generated.yaml:573` "analytics:" / `graph/example.generated.yaml:578` "type: Input" / `graph/example.generated.yaml:575` "endpoint: orderProcessed" — `subject:40de32d305f1 rule:2e78dd3a737a`
- [x] SA-EFFECT-001 — `analyticsService/analytics/consumeOrderProcessed` — ok — `graph/example.generated.yaml:575` "endpoint: orderProcessed" / `analyticsservice/src/internal/functions/analytics/count_order_processed.rs:42` "counter.fetch_add(1, Ordering::Relaxed);" — `subject:e2122be756dc rule:a23fdf0f101d`
