use async_trait::async_trait;

use servicelib::{
    MessageContext, Payload,
    datasink::kafka::{EndpointHandler, HandlerResult, SinkMessage, StreamContext},
    runtime::environment::{RuntimeResult, ServiceEnvironment},
};

use example_model::types::OrderProcessed;

/// Exchange at-least-once OrderProcessed events keyed by order ID for partitioning. Include a
/// stable event ID so consumers can recognize redelivery of the same result.
/// Producers include the final status, processing time, total and confirmed item counts, and a
/// failure reason for unsuccessful orders.
/// Consumers decode the event and mark its Kafka message processed only after the pipeline
/// handles it successfully.
#[derive(Default)]
pub struct OrderProcessedEndpointSink;

#[async_trait]
impl EndpointHandler<(), OrderProcessed, String, String> for OrderProcessedEndpointSink {
    async fn begin_request(
        &self,
        context: MessageContext,
        _stream: StreamContext<OrderProcessed, String, String>,
    ) -> Result<(MessageContext, ()), Box<dyn std::error::Error + Send + Sync>> {
        Ok((context, ()))
    }

    async fn consume_message(
        &self,
        _context: MessageContext,
        _stream: StreamContext<OrderProcessed, String, String>,
        _state: &mut (),
        value: Payload<OrderProcessed>,
        message: &mut SinkMessage<String, String>,
    ) -> HandlerResult {
        let (key, body) = encode_event(&value)?;
        message.key = Some(key);
        message.value = body;
        message.send(|_partition, _offset, error| delivery_result(error));
        Ok(())
    }

    async fn end_request(
        &self,
        _context: MessageContext,
        _stream: StreamContext<OrderProcessed, String, String>,
        _result: &HandlerResult,
        _state: (),
    ) {
    }
}

/// The order ID is the partition key: events of one order keep their sequence.
fn encode_event(event: &OrderProcessed) -> serde_json::Result<(Vec<u8>, Vec<u8>)> {
    Ok((
        event.order_id.as_bytes().to_vec(),
        serde_json::to_vec(event)?,
    ))
}

/// An empty text means that Kafka accepted the event.
fn delivery_result(error: Option<Box<dyn std::error::Error + Send + Sync>>) -> String {
    let Some(error) = error else {
        return String::new();
    };
    // The result carries only text, so the log keeps the complete cause.
    tracing::error!(
        error = error.as_ref() as &(dyn std::error::Error + 'static),
        "order processed event delivery failed"
    );
    error.to_string()
}

#[derive(Default)]
pub struct OrderProcessedEndpointSinkDependencies {}

pub async fn make_order_processed_endpoint_sink(
    _context: MessageContext,
    _config: servicelib::runtime::config::KafkaEndpointConfig,
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<OrderProcessedEndpointSinkDependencies>,
) -> RuntimeResult<OrderProcessedEndpointSink> {
    Ok(OrderProcessedEndpointSink)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal::functions::test_support::RecordedErrors;

    #[test]
    fn encodes_event_with_order_id_as_partition_key() {
        let event = OrderProcessed {
            order_id: "order-1".into(),
            status: "FAILED".into(),
            processed_at: "2026-01-02T03:04:05Z".into(),
            total_items: 3,
            confirmed_items: 1,
            failure_reason: "out of stock".into(),
            event_id: "event-1".into(),
        };

        let (key, body) = encode_event(&event).unwrap();

        assert_eq!(key, b"order-1");
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&body).unwrap(),
            serde_json::json!({
                "order_id": "order-1",
                "status": "FAILED",
                "processed_at": "2026-01-02T03:04:05Z",
                "total_items": 3,
                "confirmed_items": 1,
                "failure_reason": "out of stock",
                "event_id": "event-1",
            })
        );
    }

    #[test]
    fn reports_a_failed_delivery() {
        let logged = RecordedErrors::default();
        let _guard = tracing::subscriber::set_default(logged.clone());
        assert_eq!(
            delivery_result(Some("broker unavailable".into())),
            "broker unavailable"
        );
        assert_eq!(logged.take(), ["broker unavailable"]);
        assert_eq!(delivery_result(None), "");
        assert!(logged.take().is_empty());
    }
}
