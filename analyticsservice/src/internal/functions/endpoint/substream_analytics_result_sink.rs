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

use crate::internal::types::AnalyticsResult;

/// Accept only the SubStream result with key substream and total 14; return an error for any
/// other result.
#[derive(Clone, Default)]
pub struct SubstreamAnalyticsResultSink;

#[async_trait]
impl EndpointHandler<(), AnalyticsResult, String> for SubstreamAnalyticsResultSink {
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
        value: Payload<AnalyticsResult>,
        _result_stream: &Stream<String>,
    ) -> HandlerResult {
        let value = value.into_value();
        if value.key == "substream" && value.total == 14 && value.kind == "substream" {
            Ok(())
        } else {
            Err(std::io::Error::other("unexpected substream analytics result").into())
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
pub struct SubstreamAnalyticsResultSinkDependencies {}

pub async fn make_substream_analytics_result_sink(
    _context: MessageContext,
    _config: servicelib::runtime::config::CustomEndpointConfig,
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<SubstreamAnalyticsResultSinkDependencies>,
) -> RuntimeResult<SubstreamAnalyticsResultSink> {
    Ok(SubstreamAnalyticsResultSink)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal::functions::test_support::*;

    #[tokio::test]
    async fn validates_expected_result() {
        let stream = stream();
        let good = AnalyticsResult {
            key: "substream".into(),
            total: 14,
            kind: "substream".into(),
        };
        let bad = AnalyticsResult {
            key: "substream".into(),
            total: 13,
            kind: "substream".into(),
        };
        let (ctx, mut state) = SubstreamAnalyticsResultSink
            .begin_request(context(), &stream)
            .await
            .unwrap();
        assert_eq!(ctx.stream_id(), Some("request-1"));
        let result = SubstreamAnalyticsResultSink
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
            SubstreamAnalyticsResultSink
                .consume_message(ctx.clone(), &stream, &mut state, Payload::new(bad), &stream)
                .await
                .is_err()
        );
        SubstreamAnalyticsResultSink
            .end_request(ctx, &stream, &result, state)
            .await;
    }
}
