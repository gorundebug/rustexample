use async_trait::async_trait;

use servicelib::{
    MessageContext,
    datasink::localsink::{EndpointHandler, HandlerResult},
    runtime::{
        common::{Payload, Stream as BusinessStream},
        environment::{ServiceEnvironment, RuntimeResult},
        stream::Stream,
    },
};

use crate::internal::types::AnalyticsEvent;

#[derive(Clone, Default)]
pub struct CycleAnalyticsResultSink;

#[async_trait]
impl EndpointHandler<(), AnalyticsEvent, String> for CycleAnalyticsResultSink {
    fn get_stream_id(&self, _context: &MessageContext, value: &AnalyticsEvent) -> String {
        value.key.clone()
    }

    async fn begin_request(
        &self,
        context: MessageContext,
        _stream: &dyn BusinessStream,
    ) -> Result<(MessageContext, ()), Box<dyn std::error::Error + Send + Sync>> {
        Ok((context, ()))
    }

    async fn consume_message(
        &self,
        _context: MessageContext,
        _stream: &dyn BusinessStream,
        _state: &mut (),
        value: Payload<AnalyticsEvent>,
        _result_stream: &Stream<String>,
    ) -> HandlerResult {
        let value = value.into_value();
        if value.key == "cycle" && value.value == 3 && value.kind == "cycle" {
            Ok(())
        } else {
            Err(std::io::Error::other("unexpected cycle analytics result").into())
        }
    }

    async fn end_request(
        &self,
        _context: MessageContext,
        _stream: &dyn BusinessStream,
        _result: &HandlerResult,
        _state: (),
    ) {
    }
}

#[derive(Default)]
pub struct CycleAnalyticsResultSinkDependencies {}

pub async fn make_cycle_analytics_result_sink(
    _context: MessageContext,
    _config: servicelib::runtime::config::CustomEndpointConfig,
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<CycleAnalyticsResultSinkDependencies>,
) -> RuntimeResult<CycleAnalyticsResultSink> {
    Ok(CycleAnalyticsResultSink)
}

#[cfg(test)]
#[path = "../test_support.rs"]
mod test_support;

#[cfg(test)]
mod tests {
    use super::*;
    use super::test_support::*;

    #[tokio::test]
    async fn validates_expected_result() {
        let stream = stream();
        let good = AnalyticsEvent { key: "cycle".into(), value: 3, kind: "cycle".into() };
        let bad = AnalyticsEvent { key: "cycle".into(), value: 2, kind: "cycle".into() };
        assert_eq!(CycleAnalyticsResultSink.get_stream_id(&context(), &good), good.key);
        let (ctx, mut state) = CycleAnalyticsResultSink.begin_request(context(), &stream).await.unwrap();
        assert_eq!(ctx.stream_id(), Some("request-1"));
        let result = CycleAnalyticsResultSink.consume_message(ctx.clone(), &stream, &mut state, Payload::new(good), &stream).await;
        assert!(result.is_ok());
        assert!(CycleAnalyticsResultSink.consume_message(ctx.clone(), &stream, &mut state, Payload::new(bad), &stream).await.is_err());
        CycleAnalyticsResultSink.end_request(ctx, &stream, &result, state).await;
    }
}
