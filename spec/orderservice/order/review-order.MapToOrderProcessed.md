# Review: MapToOrderProcessed

| Field | Value |
|-------|-------|
| Task | `task-order.MapToOrderProcessed.md` |
| Subject | `orderservice/src/internal/functions/order/map_to_order_processed.rs` |
| Identity | `orderservice/rust/order/MapToOrderProcessed/operator` |

- [x] SA-MAKER-003 — ok — `orderservice/src/internal/functions/order/map_to_order_processed.rs:73` "pub async fn make_map_to_order_processed(" / `orderservice/src/internal/functions/order/map_to_order_processed.rs:71` "pub struct MapToOrderProcessedDependencies {}" / `orderservice/src/internal/functions/order/map_to_order_processed.rs:79` "Ok(MapToOrderProcessed)" — `subject:b8a179d6a149 rule:fa40bcf4242b`
- [x] SA-MAKER-005 — ok — `orderservice/src/internal/functions/order/map_to_order_processed.rs:73` "pub async fn make_map_to_order_processed(" / `orderservice/src/internal/app/makers.generated.rs:132` "make_map_to_order_processed(context, config, environment, None).await" — `subject:b8a179d6a149 rule:dbc8eaff63e2`
- [x] SA-TASK-006 — ok — `orderservice/src/internal/functions/order/map_to_order_processed.rs:39` "item_ids.sort_unstable();" / `orderservice/src/internal/functions/order/map_to_order_processed.rs:59` "failure_reason: if value.status == \"CONFIRMED\" {" — "Nothing described is missing: the event ID consists of the order ID, the kind and the sorted item IDs; status, time, counts and failure reason are filled." — `subject:ca8e45455a9d rule:c2d8f85e0cd8`
