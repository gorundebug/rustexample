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

/// Accept only the two-way join results with key high-value and total 30 or key standard and
/// total 3; return an error for any other result.
#[derive(Clone, Default)]
pub struct JoinedAnalyticsSink;
#[async_trait]
impl EndpointHandler<(), AnalyticsResult, String> for JoinedAnalyticsSink {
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
        let expected = match value.key.as_str() {
            "high-value" => Some(30),
            "standard" => Some(3),
            _ => None,
        };
        if expected == Some(value.total) && value.kind == "join" {
            Ok(())
        } else {
            Err(std::io::Error::other("unexpected joined analytics result").into())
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
pub struct JoinedAnalyticsSinkDependencies {}

pub async fn make_joined_analytics_sink(
    _context: MessageContext,
    _config: servicelib::runtime::config::CustomEndpointConfig,
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<JoinedAnalyticsSinkDependencies>,
) -> RuntimeResult<JoinedAnalyticsSink> {
    Ok(JoinedAnalyticsSink)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal::functions::test_support::*;

    #[tokio::test]
    async fn validates_expected_result() {
        let stream = stream();
        let joined = |key: &str, total, kind: &str| AnalyticsResult {
            key: key.into(),
            total,
            kind: kind.into(),
        };
        let (ctx, mut state) = JoinedAnalyticsSink
            .begin_request(context(), &stream)
            .await
            .unwrap();
        assert_eq!(ctx.stream_id(), Some("request-1"));
        for (value, accepted) in [
            (joined("high-value", 30, "join"), true),
            (joined("standard", 3, "join"), true),
            (joined("high-value", 31, "join"), false),
            (joined("standard", 30, "join"), false),
            (joined("other", 3, "join"), false),
            (joined("standard", 3, "multi"), false),
        ] {
            let result = JoinedAnalyticsSink
                .consume_message(
                    ctx.clone(),
                    &stream,
                    &mut state,
                    Payload::new(value),
                    &stream,
                )
                .await;
            assert_eq!(result.is_ok(), accepted);
        }
        JoinedAnalyticsSink
            .end_request(ctx, &stream, &Ok(()), state)
            .await;
    }
}
