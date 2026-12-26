use std::sync::Arc;

use async_trait::async_trait;
use tokio::sync::Mutex;

use servicelib::{
    MessageContext,
    datasource::kafka::{
        CheckpointOffsets, ConsumerMessage, EndpointHandler, HandlerError, HandlerResult,
        ResultCallback, ResultContext, StreamContext,
    },
    runtime::environment::{RuntimeResult, ServiceEnvironment},
};

use example_model::types::OrderProcessed;

#[derive(Clone, Default)]
pub struct OrderProcessedEndpointSource;

#[async_trait]
impl EndpointHandler<(), OrderProcessed, OrderProcessed, String> for OrderProcessedEndpointSource {
    fn restore_checkpoint(
        &self,
        _context: &MessageContext,
        _stream: &StreamContext<OrderProcessed, OrderProcessed, String>,
    ) -> HandlerResult<Option<CheckpointOffsets>> {
        // No externally restored durable state: retain broker-managed positions.
        Ok(None)
    }

    async fn on_error(
        &self,
        context: MessageContext,
        stream: StreamContext<OrderProcessed, OrderProcessed, String>,
        error: HandlerError,
    ) {
        stream.error_collect(context, error.to_string()).await;
    }

    fn concurrency(
        &self,
        _stream: &StreamContext<OrderProcessed, OrderProcessed, String>,
    ) -> usize {
        0
    }

    async fn begin_request(
        &self,
        context: MessageContext,
        _stream: StreamContext<OrderProcessed, OrderProcessed, String>,
    ) -> Result<(MessageContext, ()), HandlerError> {
        Ok((context, ()))
    }

    async fn consume_message(
        &self,
        context: MessageContext,
        stream: StreamContext<OrderProcessed, OrderProcessed, String>,
        _state: Arc<Mutex<()>>,
        message: ConsumerMessage,
        result: Arc<ResultContext<(), OrderProcessed, OrderProcessed, String>>,
    ) -> HandlerResult {
        let value: OrderProcessed = serde_json::from_slice(&message.value)?;
        if value.event_id.is_empty() {
            return Err("order processed event ID is required".into());
        }
        let message_id = value.event_id.clone();
        let done = Arc::clone(&result);
        let callback: ResultCallback<(), OrderProcessed, OrderProcessed, String> =
            Arc::new(move |_context, _stream, _state, _value| {
                let message = message.clone();
                let done = Arc::clone(&done);
                Box::pin(async move {
                    message.mark_message("processed");
                    done.done();
                    true
                })
            });
        result.set_result_callback(message_id, callback);
        stream.collect(context, value).await;
        Ok(())
    }

    async fn get_message_id(
        &self,
        _context: &MessageContext,
        _stream: &StreamContext<OrderProcessed, OrderProcessed, String>,
        _state: Arc<Mutex<()>>,
        value: &OrderProcessed,
    ) -> String {
        value.event_id.clone()
    }

    async fn end_request(
        &self,
        _context: MessageContext,
        _stream: StreamContext<OrderProcessed, OrderProcessed, String>,
        _result: &HandlerResult,
        _state: Arc<Mutex<()>>,
    ) {
    }
}

#[derive(Default)]
pub struct OrderProcessedEndpointSourceDependencies {}

pub async fn make_order_processed_endpoint_source(
    _context: MessageContext,
    _config: servicelib::runtime::config::KafkaEndpointConfig,
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<OrderProcessedEndpointSourceDependencies>,
) -> RuntimeResult<OrderProcessedEndpointSource> {
    Ok(OrderProcessedEndpointSource)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal::functions::test_support::*;

    #[tokio::test]
    async fn uses_broker_managed_checkpoint_and_order_correlation_key() {
        let out = Arc::new(Recording::default());
        let stream = input(out);
        let value = OrderProcessed {
            order_id: "order-1".into(),
            event_id: "event-1".into(),
            ..Default::default()
        };
        assert!(
            OrderProcessedEndpointSource
                .restore_checkpoint(&context(), &stream)
                .unwrap()
                .is_none()
        );
        assert_eq!(OrderProcessedEndpointSource.concurrency(&stream), 0);
        let (ctx, state) = OrderProcessedEndpointSource
            .begin_request(context(), stream.clone())
            .await
            .unwrap();
        assert_eq!(ctx.stream_id(), Some("request-1"));
        let state = Arc::new(Mutex::new(state));
        assert_eq!(
            OrderProcessedEndpointSource
                .get_message_id(&ctx, &stream, state.clone(), &value)
                .await,
            "event-1"
        );
        OrderProcessedEndpointSource
            .end_request(ctx, stream, &Ok(()), state)
            .await;
    }
}
