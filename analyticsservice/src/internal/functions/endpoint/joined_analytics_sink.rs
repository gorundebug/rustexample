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
        let good = AnalyticsResult {
            key: "high-value".into(),
            total: 30,
            kind: "join".into(),
        };
        let bad = AnalyticsResult {
            key: "high-value".into(),
            total: 31,
            kind: "join".into(),
        };
        let (ctx, mut state) = JoinedAnalyticsSink
            .begin_request(context(), &stream)
            .await
            .unwrap();
        assert_eq!(ctx.stream_id(), Some("request-1"));
        let result = JoinedAnalyticsSink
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
            JoinedAnalyticsSink
                .consume_message(ctx.clone(), &stream, &mut state, Payload::new(bad), &stream)
                .await
                .is_err()
        );
        JoinedAnalyticsSink
            .end_request(ctx, &stream, &result, state)
            .await;
    }
}
