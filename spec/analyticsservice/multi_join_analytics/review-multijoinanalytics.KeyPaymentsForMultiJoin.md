# Review: KeyPaymentsForMultiJoin

| Field | Value |
|-------|-------|
| Task | `task-multijoinanalytics.KeyPaymentsForMultiJoin.md` |
| Subject | `analyticsservice/src/internal/functions/multijoinanalytics/key_payments_for_multi_join.rs` |
| Identity | `analyticsservice/rust/multijoinanalytics/KeyPaymentsForMultiJoin/operator` |

- [x] SA-MAKER-003 — ok — `analyticsservice/src/internal/functions/multijoinanalytics/key_payments_for_multi_join.rs:37` "pub async fn make_key_payments_for_multi_join(" / `analyticsservice/src/internal/functions/multijoinanalytics/key_payments_for_multi_join.rs:35` "pub struct KeyPaymentsForMultiJoinDependencies {}" / `analyticsservice/src/internal/functions/multijoinanalytics/key_payments_for_multi_join.rs:43` "Ok(KeyPaymentsForMultiJoin)" — `subject:37927a60a0f6 rule:fa40bcf4242b`
- [x] SA-MAKER-005 — ok — `analyticsservice/src/internal/functions/multijoinanalytics/key_payments_for_multi_join.rs:37` "pub async fn make_key_payments_for_multi_join(" / `analyticsservice/src/internal/app/makers.generated.rs:508` "make_key_payments_for_multi_join(context, config, environment, None).await" — `subject:37927a60a0f6 rule:dbc8eaff63e2`
- [x] SA-TASK-006 — ok — `analyticsservice/src/internal/functions/multijoinanalytics/key_payments_for_multi_join.rs:27` "key: value.key.clone()," / `analyticsservice/src/internal/functions/multijoinanalytics/key_payments_for_multi_join.rs:28` "value: value.clone()," — "Nothing described is missing: the event is keyed by its correlation key and passed on as it is." — `subject:ac41c7027f29 rule:c2d8f85e0cd8`
