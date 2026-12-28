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

/// Produce one analytics event with key cycle and value 0 that starts the finite feedback cycle.
#[derive(Clone, Default)]
pub struct CycleAnalyticsInputSource;

#[async_trait]
impl DataProducer<AnalyticsEvent> for CycleAnalyticsInputSource {
    async fn start(
        &self,
        context: MessageContext,
        consumer: Arc<impl Consumer<AnalyticsEvent> + 'static>,
    ) -> HandlerResult {
        consumer
            .consume(
                context,
                Payload::new(AnalyticsEvent {
                    key: "cycle".into(),
                    value: 0,
                    kind: "cycle".into(),
                }),
            )
            .await;
        Ok(())
    }

    async fn stop(&self, _context: MessageContext) {}
}

#[async_trait]
impl EndpointHandler<(), AnalyticsEvent, (), String> for CycleAnalyticsInputSource {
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
pub struct CycleAnalyticsInputSourceDependencies {}

pub async fn make_cycle_analytics_input_source(
    _context: MessageContext,
    _config: servicelib::runtime::config::CustomEndpointConfig,
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<CycleAnalyticsInputSourceDependencies>,
) -> RuntimeResult<CycleAnalyticsInputSource> {
    Ok(CycleAnalyticsInputSource)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal::functions::test_support::*;

    #[tokio::test]
    async fn produces_canonical_events() {
        let out = Arc::new(Recording::<AnalyticsEvent>::default());
        CycleAnalyticsInputSource
            .start(context(), out.clone())
            .await
            .unwrap();
        CycleAnalyticsInputSource.stop(context()).await;
        let actual = out.take();
        let values = actual
            .iter()
            .map(|value| (value.key.as_str(), value.value, value.kind.as_str()))
            .collect::<Vec<_>>();
        assert_eq!(values, vec![("cycle", 0, "cycle")]);
    }
}
