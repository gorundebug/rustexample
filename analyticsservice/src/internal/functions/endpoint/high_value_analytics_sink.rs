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

/// Accept only the multi-way join result with key high-value and total 60; return an error for
/// any other result.
#[derive(Clone, Default)]
pub struct HighValueAnalyticsSink;
#[async_trait]
impl EndpointHandler<(), AnalyticsResult, String> for HighValueAnalyticsSink {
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
        if value.key == "high-value" && value.total == 60 && value.kind == "multi" {
            Ok(())
        } else {
            Err(std::io::Error::other("unexpected high-value analytics result").into())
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
pub struct HighValueAnalyticsSinkDependencies {}

pub async fn make_high_value_analytics_sink(
    _context: MessageContext,
    _config: servicelib::runtime::config::CustomEndpointConfig,
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<HighValueAnalyticsSinkDependencies>,
) -> RuntimeResult<HighValueAnalyticsSink> {
    Ok(HighValueAnalyticsSink)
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
            total: 60,
            kind: "multi".into(),
        };
        let bad = AnalyticsResult {
            key: "high-value".into(),
            total: 59,
            kind: "multi".into(),
        };
        let (ctx, mut state) = HighValueAnalyticsSink
            .begin_request(context(), &stream)
            .await
            .unwrap();
        assert_eq!(ctx.stream_id(), Some("request-1"));
        let result = HighValueAnalyticsSink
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
            HighValueAnalyticsSink
                .consume_message(ctx.clone(), &stream, &mut state, Payload::new(bad), &stream)
                .await
                .is_err()
        );
        HighValueAnalyticsSink
            .end_request(ctx, &stream, &result, state)
            .await;
    }
}
