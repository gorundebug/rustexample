use std::sync::Arc;

use async_trait::async_trait;
use tokio::sync::Mutex;

use servicelib::{
    MessageContext, Payload,
    datasource::grpc::{EndpointHandler, HandlerResult, ResultContext, Sender, StreamContext},
    runtime::environment::{RuntimeResult, ServiceEnvironment},
};

use example_model::types::{OrderItem, OrderItemResult};
use inventory_service_api::inventoryserviceapi::processorderitem::{
    ProcessOrderItemRequest, ProcessOrderItemResponse,
};

/// Reserve inventory for one order item using its order ID, item ID, SKU, and quantity.
/// Return the available quantity, reservation outcome, and status. The caller combines this
/// response with the original identity, requested quantity, and unit price.
/// If the inventory call fails, the caller returns a non-reserved PROCESSING_ERROR result with
/// the failure message.
#[derive(Clone, Default)]
pub struct ProcessOrderItemSource;

#[async_trait]
impl
    EndpointHandler<
        (),
        ProcessOrderItemRequest,
        ProcessOrderItemResponse,
        OrderItem,
        OrderItemResult,
        OrderItemResult,
    > for ProcessOrderItemSource
{
    async fn begin_request(
        &self,
        context: MessageContext,
        _stream: StreamContext<OrderItem, OrderItemResult, OrderItemResult>,
    ) -> HandlerResult<(MessageContext, ())> {
        Ok((context, ()))
    }

    async fn consume_message(
        &self,
        context: MessageContext,
        stream: StreamContext<OrderItem, OrderItemResult, OrderItemResult>,
        _state: Arc<Mutex<()>>,
        request: ProcessOrderItemRequest,
        result_context: Arc<
            ResultContext<
                (),
                OrderItem,
                ProcessOrderItemResponse,
                OrderItemResult,
                OrderItemResult,
            >,
        >,
        _sender: Arc<dyn Sender<ProcessOrderItemResponse>>,
    ) -> HandlerResult<MessageContext> {
        let item_id = request.item_id.clone();
        result_context.set_result_callback(
            item_id,
            Arc::new(
                move |context, _stream, _state, value: Payload<OrderItemResult>, sender| {
                    Box::pin(async move {
                        let sent = sender
                            .send(
                                context,
                                ProcessOrderItemResponse {
                                    available_qty: value.available_qty,
                                    reserved: value.reserved,
                                    status: value.status.clone(),
                                },
                            )
                            .await;
                        if let Err(error) = sent {
                            tracing::error!(
                                error = error.as_ref() as &(dyn std::error::Error + 'static),
                                "failed to send order item response"
                            );
                        }
                        true
                    })
                },
            ),
        );
        stream
            .collect(
                context.clone(),
                OrderItem {
                    order_id: request.order_id,
                    item_id: request.item_id,
                    sku: request.sku,
                    quantity: request.quantity,
                    unit_price: 0.0,
                },
            )
            .await;
        Ok(context)
    }

    async fn get_message_id(
        &self,
        _context: &MessageContext,
        _stream: &StreamContext<OrderItem, OrderItemResult, OrderItemResult>,
        _state: Arc<Mutex<()>>,
        value: &OrderItemResult,
    ) -> String {
        value.item_id.clone()
    }

    async fn eof(
        &self,
        _context: MessageContext,
        _stream: StreamContext<OrderItem, OrderItemResult, OrderItemResult>,
        _state: Arc<Mutex<()>>,
    ) {
    }

    async fn end_request(
        &self,
        _context: MessageContext,
        _stream: StreamContext<OrderItem, OrderItemResult, OrderItemResult>,
        result: &HandlerResult,
        _state: Arc<Mutex<()>>,
    ) -> HandlerResult {
        match result {
            Ok(()) => Ok(()),
            Err(error) => {
                // The borrowed error cannot be returned, so the log keeps the complete cause.
                tracing::error!(
                    error = error.as_ref() as &(dyn std::error::Error + 'static),
                    "order item request failed"
                );
                Err(error.to_string().into())
            }
        }
    }
}

#[derive(Default)]
pub struct ProcessOrderItemSourceDependencies {}

pub async fn make_process_order_item_source(
    _context: MessageContext,
    _config: servicelib::runtime::config::GrpcEndpointConfig,
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<ProcessOrderItemSourceDependencies>,
) -> RuntimeResult<ProcessOrderItemSource> {
    Ok(ProcessOrderItemSource)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal::functions::test_support::*;

    #[tokio::test]
    async fn preserves_request_context_and_correlates_item_id() {
        let stream = input(Arc::new(Recording::default()));
        let (ctx, state) = ProcessOrderItemSource
            .begin_request(context(), stream.clone())
            .await
            .unwrap();
        assert_eq!(ctx.stream_id(), Some("request-1"));
        let state = Arc::new(Mutex::new(state));
        let result = OrderItemResult {
            item_id: "item-1".into(),
            ..Default::default()
        };
        assert_eq!(
            ProcessOrderItemSource
                .get_message_id(&ctx, &stream, state, &result)
                .await,
            "item-1"
        );
    }

    #[tokio::test]
    async fn failed_request_is_logged_and_returned() {
        let stream = input(Arc::new(Recording::default()));
        let logged = RecordedErrors::default();
        let _guard = tracing::subscriber::set_default(logged.clone());
        let result = ProcessOrderItemSource
            .end_request(
                context(),
                stream,
                &Err("client disconnected".into()),
                Arc::new(Mutex::new(())),
            )
            .await;
        assert_eq!(result.unwrap_err().to_string(), "client disconnected");
        assert_eq!(logged.take(), ["client disconnected"]);
    }

    #[tokio::test]
    async fn unary_endpoint_returns_correlated_reservation_and_propagates_cancellation() {
        use servicelib::{
            Consumer,
            api::GrpcMethodType,
            datasource::grpc::make_grpc_no_streaming_endpoint_consumer,
            operators::InputStream,
            runtime::{
                config::{
                    CallSemantics, GrpcDataConnectorConfig, GrpcEndpointConfig, InputStreamConfig,
                    RuntimeConfig, StreamConfig,
                },
                environment::RuntimeEnvironment,
                stream::Stream,
            },
        };
        struct Pipeline {
            results: Stream<OrderItemResult>,
        }
        impl Consumer<OrderItem> for Pipeline {
            async fn consume(&self, context: MessageContext, item: Payload<OrderItem>) {
                assert_eq!(item.order_id, "order-1");
                assert_eq!(item.sku, "SKU-001");
                assert_eq!(item.quantity, 2);
                assert_eq!(item.unit_price, 0.0);
                if item.item_id == "cancel" {
                    context.cancel();
                    return;
                }
                let reserved = item.item_id == "confirmed";
                self.results
                    .emit(
                        context,
                        Payload::new(OrderItemResult {
                            order_id: item.order_id.clone(),
                            item_id: item.item_id.clone(),
                            available_qty: if reserved { 2 } else { 1 },
                            reserved,
                            status: if reserved {
                                "CONFIRMED"
                            } else {
                                "OUT_OF_STOCK"
                            }
                            .into(),
                            ..Default::default()
                        }),
                    )
                    .await;
            }
        }
        let env = RuntimeEnvironment::default();
        let config = InputStreamConfig {
            stream: StreamConfig::new(1, "inventory input"),
            endpoint_id: 4,
        };
        env.publish_runtime_config(Arc::new(
            RuntimeConfig::from_parts(
                CallSemantics::FunctionCall,
                [],
                [config.clone().into()],
                [],
                [GrpcDataConnectorConfig {
                    properties: Default::default(),
                    id: 10,
                    name: "inventory".into(),
                    address: "http://localhost".into(),
                    connections_count: 1,
                }
                .into()],
                [GrpcEndpointConfig {
                    properties: Default::default(),
                    id: 4,
                    name: "reserve".into(),
                    id_data_connector: 10,
                    tracing_enabled: false,
                    grpc_method_type: GrpcMethodType::NoStreaming,
                }
                .into()],
                [],
            )
            .unwrap(),
        ))
        .unwrap();
        let input = InputStream::new(&config, env.clone());
        let results = Stream::new(&StreamConfig::new(2, "result"), env);
        input.set_source(&results).unwrap();
        input
            .stream()
            .try_set_consumer(Arc::new(Pipeline { results }), 2)
            .unwrap();
        let endpoint =
            make_grpc_no_streaming_endpoint_consumer(input, ProcessOrderItemSource).unwrap();
        for (id, reserved, status, available) in [
            ("confirmed", true, "CONFIRMED", 2),
            ("unavailable", false, "OUT_OF_STOCK", 1),
        ] {
            let response = endpoint
                .handle(
                    context(),
                    ProcessOrderItemRequest {
                        order_id: "order-1".into(),
                        item_id: id.into(),
                        sku: "SKU-001".into(),
                        quantity: 2,
                    },
                )
                .await
                .unwrap();
            assert_eq!(response.reserved, reserved);
            assert_eq!(response.status, status);
            assert_eq!(response.available_qty, available);
        }
        let failure = endpoint
            .handle(
                context(),
                ProcessOrderItemRequest {
                    order_id: "order-1".into(),
                    item_id: "cancel".into(),
                    sku: "SKU-001".into(),
                    quantity: 2,
                },
            )
            .await;
        assert!(failure.is_err());
    }
}
