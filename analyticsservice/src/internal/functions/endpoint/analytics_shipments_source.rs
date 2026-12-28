use std::sync::Arc;

use async_trait::async_trait;

use servicelib::{
    MessageContext,
    datasource::localsource::{
        DataProducer, EndpointHandler, HandlerError, HandlerResult, ResultContext,
    },
    runtime::{
        common::{Consumer, Payload},
        datasource::StreamContext,
        environment::{RuntimeResult, ServiceEnvironment},
    },
};

use crate::internal::types::AnalyticsEvent;

/// Produce two shipment analytics events for the multi-way join example: key high-value with
/// value 30 and key standard with value 3.
#[derive(Clone, Default)]
pub struct AnalyticsShipmentsSource;
#[async_trait]
impl DataProducer<AnalyticsEvent> for AnalyticsShipmentsSource {
    async fn start(
        &self,
        context: MessageContext,
        consumer: Arc<impl Consumer<AnalyticsEvent> + 'static>,
    ) -> HandlerResult {
        for value in [
            AnalyticsEvent {
                key: "high-value".into(),
                value: 30,
                kind: "shipment".into(),
            },
            AnalyticsEvent {
                key: "standard".into(),
                value: 3,
                kind: "shipment".into(),
            },
        ] {
            consumer.consume(context.clone(), Payload::new(value)).await;
        }
        Ok(())
    }
    async fn stop(&self, _context: MessageContext) {}
}
#[async_trait]
impl EndpointHandler<(), AnalyticsEvent, (), String> for AnalyticsShipmentsSource {
    fn concurrency(&self, _stream: &StreamContext<AnalyticsEvent, (), String>) -> usize {
        0
    }
    async fn begin_request(
        &self,
        context: MessageContext,
        _stream: StreamContext<AnalyticsEvent, (), String>,
    ) -> Result<(MessageContext, ()), HandlerError> {
        Ok((context, ()))
    }
    async fn consume_message(
        &self,
        context: MessageContext,
        stream: StreamContext<AnalyticsEvent, (), String>,
        _state: Arc<()>,
        value: Payload<AnalyticsEvent>,
        result: Arc<ResultContext<(), AnalyticsEvent, (), String>>,
    ) -> HandlerResult {
        stream.collect(context, value.into_value()).await;
        result.done();
        Ok(())
    }
    fn get_message_id(
        &self,
        _context: &MessageContext,
        _stream: &StreamContext<AnalyticsEvent, (), String>,
        _state: &(),
        _value: &(),
    ) -> String {
        String::new()
    }
    async fn end_request(
        &self,
        _context: MessageContext,
        _stream: StreamContext<AnalyticsEvent, (), String>,
        _result: &HandlerResult,
        _state: Arc<()>,
    ) {
    }
}
#[derive(Default)]
pub struct AnalyticsShipmentsSourceDependencies {}

pub async fn make_analytics_shipments_source(
    _context: MessageContext,
    _config: servicelib::runtime::config::CustomEndpointConfig,
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<AnalyticsShipmentsSourceDependencies>,
) -> RuntimeResult<AnalyticsShipmentsSource> {
    Ok(AnalyticsShipmentsSource)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal::functions::test_support::*;

    #[tokio::test]
    async fn produces_canonical_events() {
        let out = Arc::new(Recording::<AnalyticsEvent>::default());
        AnalyticsShipmentsSource
            .start(context(), out.clone())
            .await
            .unwrap();
        AnalyticsShipmentsSource.stop(context()).await;
        let actual = out.take();
        let values = actual
            .iter()
            .map(|value| (value.key.as_str(), value.value, value.kind.as_str()))
            .collect::<Vec<_>>();
        assert_eq!(
            values,
            vec![("high-value", 30, "shipment"), ("standard", 3, "shipment")]
        );
    }
}
