# Review: MapOrderItemResultToOrderState

| Field | Value |
|-------|-------|
| Task | `task-order.MapOrderItemResultToOrderState.md` |
| Subject | `orderservice/src/internal/functions/order/map_order_item_result_to_order_state.rs` |
| Identity | `orderservice/rust/order/MapOrderItemResultToOrderState/operator` |

- [x] SA-MAKER-003 — ok — `orderservice/src/internal/functions/order/map_order_item_result_to_order_state.rs:51` "pub async fn make_map_order_item_result_to_order_state(" / `orderservice/src/internal/functions/order/map_order_item_result_to_order_state.rs:49` "pub struct MapOrderItemResultToOrderStateDependencies {}" / `orderservice/src/internal/functions/order/map_order_item_result_to_order_state.rs:57` "Ok(MapOrderItemResultToOrderState)" — `subject:e5e082d3e782 rule:fa40bcf4242b`
- [x] SA-MAKER-005 — ok — `orderservice/src/internal/functions/order/map_order_item_result_to_order_state.rs:51` "pub async fn make_map_order_item_result_to_order_state(" / `orderservice/src/internal/app/makers.generated.rs:118` "make_map_order_item_result_to_order_state(" — `subject:e5e082d3e782 rule:dbc8eaff63e2`
- [x] SA-TASK-006 — ok — `orderservice/src/internal/functions/order/map_order_item_result_to_order_state.rs:29` "let status = if value.reserved {" / `orderservice/src/internal/functions/order/map_order_item_result_to_order_state.rs:39` "confirmed_items: vec![value.clone()]," — "Nothing described is missing: one result, its order ID, the status by reservation and the time are set." — `subject:f2ed5e67ef3c rule:c2d8f85e0cd8`
