use std::sync::Arc;

use async_trait::async_trait;
use tokio::sync::Mutex;

use servicelib::{
    MessageContext, Payload,
    datasink::grpc::{EndpointHandler, HandlerResult, ResultContext, Sender, StreamContext},
    runtime::environment::{RuntimeResult, ServiceEnvironment},
};

use crate::internal::types::OrderState;
use example_model::types::{OrderItem, OrderItemResult};
use inventory_service_api::inventoryserviceapi::processorderitem::{
    ProcessOrderItemRequest, ProcessOrderItemResponse,
};

/// Reserve inventory for one order item using its order ID, item ID, SKU, and quantity.
/// Return the available quantity, reservation outcome, and status. The caller combines this
/// response with the original identity, requested quantity, and unit price.
/// If the inventory call fails, the caller returns a non-reserved PROCESSING_ERROR result with
/// the failure message.
#[derive(Default)]
pub struct ProcessOrderItemSink;

#[derive(Default)]
pub struct ProcessOrderItemSinkState {
    order_id: String,
    item_id: String,
    sku: String,
    requested_qty: i32,
    unit_price: f64,
}

#[async_trait]
impl
    EndpointHandler<
        ProcessOrderItemSinkState,
        ProcessOrderItemRequest,
        ProcessOrderItemResponse,
        OrderItem,
        OrderItemResult,
        OrderState,
    > for ProcessOrderItemSink
{
    async fn begin_request(
        &self,
        context: MessageContext,
        _stream: StreamContext<OrderItem, OrderItemResult, OrderState>,
    ) -> HandlerResult<(MessageContext, ProcessOrderItemSinkState)> {
        Ok((context, ProcessOrderItemSinkState::default()))
    }

    async fn consume_message(
        &self,
        context: MessageContext,
        _stream: StreamContext<OrderItem, OrderItemResult, OrderState>,
        state: Arc<Mutex<ProcessOrderItemSinkState>>,
        value: Payload<OrderItem>,
        sender: &dyn Sender<ProcessOrderItemRequest>,
        _result_context: ResultContext,
    ) -> HandlerResult {
        let mut state = state.lock().await;
        state.order_id = value.order_id.clone();
        state.item_id = value.item_id.clone();
        state.sku = value.sku.clone();
        state.requested_qty = value.quantity;
        state.unit_price = value.unit_price;
        sender
            .send(
                context,
                ProcessOrderItemRequest {
                    order_id: value.order_id.clone(),
                    item_id: value.item_id.clone(),
                    sku: value.sku.clone(),
                    quantity: value.quantity,
                },
            )
            .await
    }

    async fn handle_response(
        &self,
        context: MessageContext,
        stream: StreamContext<OrderItem, OrderItemResult, OrderState>,
        state: Arc<Mutex<ProcessOrderItemSinkState>>,
        response: ProcessOrderItemResponse,
    ) -> HandlerResult {
        let state = state.lock().await;
        stream
            .collect(
                context,
                OrderItemResult {
                    order_id: state.order_id.clone(),
                    item_id: state.item_id.clone(),
                    sku: state.sku.clone(),
                    requested_qty: state.requested_qty,
                    available_qty: response.available_qty,
                    reserved: response.reserved,
                    status: response.status,
                    unit_price: state.unit_price,
                    error: String::new(),
                },
            )
            .await;
        Ok(())
    }

    async fn end_request(
        &self,
        context: MessageContext,
        stream: StreamContext<OrderItem, OrderItemResult, OrderState>,
        result: &HandlerResult,
        state: Arc<Mutex<ProcessOrderItemSinkState>>,
    ) {
        let Err(error) = result else {
            return;
        };
        tracing::error!(
            error = error.as_ref() as &(dyn std::error::Error + 'static),
            "order item request failed"
        );
        let state = state.lock().await;
        stream
            .collect(
                context,
                OrderItemResult {
                    order_id: state.order_id.clone(),
                    item_id: state.item_id.clone(),
                    sku: state.sku.clone(),
                    requested_qty: state.requested_qty,
                    available_qty: 0,
                    reserved: false,
                    status: "PROCESSING_ERROR".to_owned(),
                    unit_price: state.unit_price,
                    error: error.to_string(),
                },
            )
            .await;
    }
}

#[derive(Default)]
pub struct ProcessOrderItemSinkDependencies {}

pub async fn make_process_order_item_sink(
    _context: MessageContext,
    _config: servicelib::runtime::config::GrpcEndpointConfig,
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<ProcessOrderItemSinkDependencies>,
) -> RuntimeResult<ProcessOrderItemSink> {
    Ok(ProcessOrderItemSink)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal::functions::test_support::*;

    use servicelib::{
        operators::SinkStreamWithResult,
        runtime::{
            config::{SinkStreamConfig, StreamConfig},
            environment::RuntimeEnvironment,
        },
    };

    struct RequestSender(Mutex<Vec<ProcessOrderItemRequest>>);
    #[async_trait]
    impl Sender<ProcessOrderItemRequest> for RequestSender {
        async fn send(
            &self,
            ctx: MessageContext,
            request: ProcessOrderItemRequest,
        ) -> HandlerResult {
            assert_eq!(ctx.stream_id(), Some("request-1"));
            self.0.lock().await.push(request);
            Ok(())
        }
    }
    #[tokio::test]
    async fn preserves_item_identity_on_response() {
        let sink = SinkStreamWithResult::<OrderItem, OrderItemResult, OrderState>::new(
            &SinkStreamConfig {
                stream: StreamConfig::new(1, "test"),
                endpoint_id: 1,
            },
            RuntimeEnvironment::default(),
        )
        .unwrap();
        let out = Arc::new(Recording::default());
        sink.stream().set_consumer(out.clone(), 2);
        let stream = StreamContext::new(Arc::downgrade(&sink));
        let (ctx, state) = ProcessOrderItemSink
            .begin_request(context(), stream.clone())
            .await
            .unwrap();
        let state = Arc::new(Mutex::new(state));
        let sender = RequestSender(Mutex::new(vec![]));
        let item = OrderItem {
            order_id: "order-1".into(),
            item_id: "item-1".into(),
            sku: "SKU".into(),
            quantity: 2,
            unit_price: 12.5,
        };
        ProcessOrderItemSink
            .consume_message(
                ctx.clone(),
                stream.clone(),
                state.clone(),
                Payload::new(item),
                &sender,
                ResultContext::default(),
            )
            .await
            .unwrap();
        let sent = sender.0.lock().await;
        assert_eq!(sent.len(), 1);
        assert_eq!(
            (
                &sent[0].order_id[..],
                &sent[0].item_id[..],
                sent[0].quantity
            ),
            ("order-1", "item-1", 2)
        );
        drop(sent);
        ProcessOrderItemSink
            .handle_response(
                ctx.clone(),
                stream.clone(),
                state.clone(),
                ProcessOrderItemResponse {
                    available_qty: 3,
                    reserved: true,
                    status: "CONFIRMED".into(),
                },
            )
            .await
            .unwrap();
        let results = out.take();
        assert_eq!(results.len(), 1);
        assert_eq!(
            (
                &results[0].order_id[..],
                &results[0].item_id[..],
                results[0].unit_price
            ),
            ("order-1", "item-1", 12.5)
        );
        assert!(results[0].reserved);
        assert_eq!(
            (
                &results[0].sku[..],
                results[0].requested_qty,
                results[0].available_qty,
                &results[0].status[..]
            ),
            ("SKU", 2, 3, "CONFIRMED")
        );
        let errors = RecordedErrors::default();
        let _subscriber = tracing::subscriber::set_default(errors.clone());
        let error: HandlerResult = Err("inventory unavailable".into());
        ProcessOrderItemSink
            .end_request(ctx, stream, &error, state)
            .await;
        let failures = out.take();
        assert_eq!(failures.len(), 1);
        let failure = &failures[0];
        assert_eq!(failure.order_id, "order-1");
        assert_eq!(failure.item_id, "item-1");
        assert_eq!(failure.unit_price, 12.5);
        assert!(!failure.reserved);
        assert_eq!(failure.status, "PROCESSING_ERROR");
        assert_eq!(failure.error, "inventory unavailable");
        assert_eq!(errors.take(), ["inventory unavailable"]);
    }
}
