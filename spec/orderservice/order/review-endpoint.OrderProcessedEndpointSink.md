# Review: OrderProcessedEndpointSink

| Field | Value |
|-------|-------|
| Task | `task-endpoint.OrderProcessedEndpointSink.md` |
| Subject | `orderservice/src/internal/functions/endpoint/order_processed_endpoint_sink.rs` |
| Identity | `orderservice/rust/endpoint/OrderProcessedEndpointSink/sink` |

- [x] SA-MAKER-003 — ok — `orderservice/src/internal/functions/endpoint/order_processed_endpoint_sink.rs:79` "pub async fn make_order_processed_endpoint_sink(" / `orderservice/src/internal/functions/endpoint/order_processed_endpoint_sink.rs:77` "pub struct OrderProcessedEndpointSinkDependencies {}" / `orderservice/src/internal/functions/endpoint/order_processed_endpoint_sink.rs:85` "Ok(OrderProcessedEndpointSink)" — `subject:0be910d5608d rule:fa40bcf4242b`
- [x] SA-MAKER-005 — ok — `orderservice/src/internal/functions/endpoint/order_processed_endpoint_sink.rs:79` "pub async fn make_order_processed_endpoint_sink(" / `orderservice/src/internal/app/makers.generated.rs:197` "make_order_processed_endpoint_sink(context, config, environment, None).await" — `subject:0be910d5608d rule:dbc8eaff63e2`
- [x] SA-TASK-006 — ok — `orderservice/src/internal/functions/endpoint/order_processed_endpoint_sink.rs:58` "event.order_id.as_bytes().to_vec()," / `orderservice/src/internal/functions/endpoint/order_processed_endpoint_sink.rs:59` "serde_json::to_vec(event)?," — "Nothing described is missing: the complete event is sent with the order ID as the key. Statements about consumers belong to the source. Not mentioned: a failed delivery becomes the error result of the sink." — `subject:b404fd50566e rule:c2d8f85e0cd8`
