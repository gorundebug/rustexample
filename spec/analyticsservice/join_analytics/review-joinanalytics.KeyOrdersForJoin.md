# Review: KeyOrdersForJoin

| Field | Value |
|-------|-------|
| Task | `task-joinanalytics.KeyOrdersForJoin.md` |
| Subject | `analyticsservice/src/internal/functions/joinanalytics/key_orders_for_join.rs` |
| Identity | `analyticsservice/rust/joinanalytics/KeyOrdersForJoin/operator` |

- [x] SA-MAKER-003 — ok — `analyticsservice/src/internal/functions/joinanalytics/key_orders_for_join.rs:39` "pub async fn make_key_orders_for_join(" / `analyticsservice/src/internal/functions/joinanalytics/key_orders_for_join.rs:37` "pub struct KeyOrdersForJoinDependencies {}" / `analyticsservice/src/internal/functions/joinanalytics/key_orders_for_join.rs:45` "Ok(KeyOrdersForJoin)" — `subject:dfddfc14f659 rule:fa40bcf4242b`
- [x] SA-MAKER-005 — ok — `analyticsservice/src/internal/functions/joinanalytics/key_orders_for_join.rs:39` "pub async fn make_key_orders_for_join(" / `analyticsservice/src/internal/app/makers.generated.rs:469` "make_key_orders_for_join(context, config, environment, None).await" — `subject:dfddfc14f659 rule:dbc8eaff63e2`
- [x] SA-TASK-006 — ok — `analyticsservice/src/internal/functions/joinanalytics/key_orders_for_join.rs:28` "key: value.key.clone()," / `analyticsservice/src/internal/functions/joinanalytics/key_orders_for_join.rs:29` "value: value.clone()," — "Nothing described is missing: the event is keyed by its correlation key and passed on as it is." — `subject:21cc18686302 rule:c2d8f85e0cd8`
