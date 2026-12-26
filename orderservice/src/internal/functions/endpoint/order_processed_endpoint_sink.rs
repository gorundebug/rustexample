use async_trait::async_trait;

use servicelib::{
    MessageContext, Payload,
    datasink::kafka::{EndpointHandler, HandlerResult, SinkMessage, StreamContext},
    runtime::environment::{RuntimeResult, ServiceEnvironment},
};

use example_model::types::OrderProcessed;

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
        message.send(|_partition, _offset, error| {
            error.map_or_else(String::new, |error| error.to_string())
        });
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
}
