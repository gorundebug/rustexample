# Review: KeyOrdersForMultiJoin

| Field | Value |
|-------|-------|
| Task | `task-multijoinanalytics.KeyOrdersForMultiJoin.md` |
| Subject | `analyticsservice/src/internal/functions/multijoinanalytics/key_orders_for_multi_join.rs` |
| Identity | `analyticsservice/rust/multijoinanalytics/KeyOrdersForMultiJoin/operator` |

- [x] SA-MAKER-003 — ok — `analyticsservice/src/internal/functions/multijoinanalytics/key_orders_for_multi_join.rs:37` "pub async fn make_key_orders_for_multi_join(" / `analyticsservice/src/internal/functions/multijoinanalytics/key_orders_for_multi_join.rs:35` "pub struct KeyOrdersForMultiJoinDependencies {}" / `analyticsservice/src/internal/functions/multijoinanalytics/key_orders_for_multi_join.rs:43` "Ok(KeyOrdersForMultiJoin)" — `subject:fd6a1a4027cf rule:fa40bcf4242b`
- [x] SA-MAKER-005 — ok — `analyticsservice/src/internal/functions/multijoinanalytics/key_orders_for_multi_join.rs:37` "pub async fn make_key_orders_for_multi_join(" / `analyticsservice/src/internal/app/makers.generated.rs:482` "make_key_orders_for_multi_join(context, config, environment, None).await" — `subject:fd6a1a4027cf rule:dbc8eaff63e2`
- [x] SA-TASK-006 — ok — `analyticsservice/src/internal/functions/multijoinanalytics/key_orders_for_multi_join.rs:27` "key: value.key.clone()," / `analyticsservice/src/internal/functions/multijoinanalytics/key_orders_for_multi_join.rs:28` "value: value.clone()," — "Nothing described is missing: the event is keyed by its correlation key and passed on as it is." — `subject:9da9679e2c38 rule:c2d8f85e0cd8`
