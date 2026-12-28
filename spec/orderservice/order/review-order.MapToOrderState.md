# Review: MapToOrderState

| Field | Value |
|-------|-------|
| Task | `task-order.MapToOrderState.md` |
| Subject | `orderservice/src/internal/functions/order/map_to_order_state.rs` |
| Identity | `orderservice/rust/order/MapToOrderState/operator` |

- [x] SA-MAKER-003 — ok — `orderservice/src/internal/functions/order/map_to_order_state.rs:46` "pub async fn make_map_to_order_state(" / `orderservice/src/internal/functions/order/map_to_order_state.rs:44` "pub struct MapToOrderStateDependencies {}" / `orderservice/src/internal/functions/order/map_to_order_state.rs:52` "Ok(MapToOrderState)" — `subject:356d780d1cfd rule:fa40bcf4242b`
- [x] SA-MAKER-005 — ok — `orderservice/src/internal/functions/order/map_to_order_state.rs:46` "pub async fn make_map_to_order_state(" / `orderservice/src/internal/app/makers.generated.rs:145` "make_map_to_order_state(context, config, environment, None).await" — `subject:356d780d1cfd rule:dbc8eaff63e2`
- [x] SA-TASK-006 — ok — `orderservice/src/internal/functions/order/map_to_order_state.rs:33` "status: \"TIMED_OUT\".to_owned()," / `orderservice/src/internal/functions/order/map_to_order_state.rs:35` "total_amount: value.total_amount," — "Nothing described is missing: the order ID, total and time are set and no item results are added." — `subject:463b41346090 rule:c2d8f85e0cd8`
