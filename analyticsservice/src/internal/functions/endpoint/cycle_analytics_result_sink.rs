use async_trait::async_trait;

use servicelib::{
    MessageContext,
    datasink::localsink::{EndpointHandler, HandlerResult},
    runtime::{
        common::{Payload, Stream as BusinessStream},
        environment::{RuntimeResult, ServiceEnvironment},
        stream::Stream,
    },
};

use crate::internal::types::AnalyticsEvent;

/// Accept only the terminal event of the feedback cycle, with key cycle and value 3; return an
/// error for any other event.
#[derive(Clone, Default)]
pub struct CycleAnalyticsResultSink;

#[async_trait]
impl EndpointHandler<(), AnalyticsEvent, String> for CycleAnalyticsResultSink {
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
mod tests {
    use super::*;
    use crate::internal::functions::test_support::*;

    #[tokio::test]
    async fn validates_expected_result() {
        let stream = stream();
        let good = AnalyticsEvent {
            key: "cycle".into(),
            value: 3,
            kind: "cycle".into(),
        };
        let bad = AnalyticsEvent {
            key: "cycle".into(),
            value: 2,
            kind: "cycle".into(),
        };
        let (ctx, mut state) = CycleAnalyticsResultSink
            .begin_request(context(), &stream)
            .await
            .unwrap();
        assert_eq!(ctx.stream_id(), Some("request-1"));
        let result = CycleAnalyticsResultSink
            .consume_message(
                ctx.clone(),
                &stream,
                &mut state,
                Payload::new(good),
                &stream,
            )
            .await;
        assert!(result.is_ok());
        assert!(
            CycleAnalyticsResultSink
                .consume_message(ctx.clone(), &stream, &mut state, Payload::new(bad), &stream)
                .await
                .is_err()
        );
        CycleAnalyticsResultSink
            .end_request(ctx, &stream, &result, state)
            .await;
    }
}
