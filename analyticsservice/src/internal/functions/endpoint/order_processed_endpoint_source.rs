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

/// Exchange at-least-once OrderProcessed events keyed by order ID for partitioning. Include a
/// stable event ID so consumers can recognize redelivery of the same result.
/// Producers include the final status, processing time, total and confirmed item counts, and a
/// failure reason for unsuccessful orders.
/// Consumers decode the event and mark its Kafka message processed only after the pipeline
/// handles it successfully.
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
        // The error stream carries only text, so the log keeps the complete cause.
        tracing::error!(
            error = error.as_ref() as &(dyn std::error::Error + 'static),
            "order processed event failed"
        );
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
        let value = decode_event(&message.value)?;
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

/// A Kafka message that is not an OrderProcessed event.
#[derive(Debug)]
struct DecodeError(serde_json::Error);

impl std::fmt::Display for DecodeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "decode OrderProcessed message: {}", self.0)
    }
}

impl std::error::Error for DecodeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

fn decode_event(payload: &[u8]) -> Result<OrderProcessed, HandlerError> {
    let value: OrderProcessed = serde_json::from_slice(payload).map_err(DecodeError)?;
    if value.event_id.is_empty() {
        return Err("order processed event ID is required".into());
    }
    Ok(value)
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

    #[test]
    fn decodes_a_complete_event_and_rejects_malformed_ones() {
        let mut event = serde_json::json!({
            "order_id": "order-1",
            "event_id": "event-1",
            "status": "PARTIALLY_CONFIRMED",
            "processed_at": "2026-01-02T03:04:05Z",
            "total_items": 2,
            "confirmed_items": 1,
            "failure_reason": "PARTIALLY_CONFIRMED",
        });
        let value = decode_event(event.to_string().as_bytes()).unwrap();
        assert_eq!(serde_json::to_value(&value).unwrap(), event);

        event["event_id"] = "".into();
        let error = decode_event(event.to_string().as_bytes()).unwrap_err();
        assert_eq!(error.to_string(), "order processed event ID is required");
        let error = decode_event(b"not json").unwrap_err();
        assert!(
            error
                .to_string()
                .starts_with("decode OrderProcessed message: ")
        );
        assert!(error.source().unwrap().is::<serde_json::Error>());
        assert!(decode_event(b"").is_err());
    }

    #[tokio::test]
    async fn transport_errors_reach_the_error_stream() {
        let input =
            servicelib::operators::InputStream::<OrderProcessed, OrderProcessed, String>::new(
                &servicelib::runtime::config::InputStreamConfig {
                    stream: servicelib::runtime::config::StreamConfig::new(1, "input"),
                    endpoint_id: 1,
                },
                servicelib::runtime::environment::RuntimeEnvironment::default(),
            );
        let errors = Arc::new(Recording::<String>::default());
        input.error_stream().set_consumer(errors.clone(), 2);
        let logged = RecordedErrors::default();
        let _guard = tracing::subscriber::set_default(logged.clone());
        OrderProcessedEndpointSource
            .on_error(
                context(),
                StreamContext::new(input),
                "broker unavailable".into(),
            )
            .await;
        assert_eq!(errors.take(), ["broker unavailable"]);
        assert_eq!(logged.take(), ["broker unavailable"]);
    }
}
