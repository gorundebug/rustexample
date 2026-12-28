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

/// Accept only the multi-way join result with key standard and total 6; return an error for any
/// other result.
#[derive(Clone, Default)]
pub struct StandardAnalyticsSink;
#[async_trait]
impl EndpointHandler<(), AnalyticsResult, String> for StandardAnalyticsSink {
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
        if value.key == "standard" && value.total == 6 && value.kind == "multi" {
            Ok(())
        } else {
            Err(std::io::Error::other("unexpected standard analytics result").into())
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
pub struct StandardAnalyticsSinkDependencies {}

pub async fn make_standard_analytics_sink(
    _context: MessageContext,
    _config: servicelib::runtime::config::CustomEndpointConfig,
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<StandardAnalyticsSinkDependencies>,
) -> RuntimeResult<StandardAnalyticsSink> {
    Ok(StandardAnalyticsSink)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal::functions::test_support::*;

    #[tokio::test]
    async fn validates_expected_result() {
        let stream = stream();
        let good = AnalyticsResult {
            key: "standard".into(),
            total: 6,
            kind: "multi".into(),
        };
        let bad = AnalyticsResult {
            key: "standard".into(),
            total: 7,
            kind: "multi".into(),
        };
        let (ctx, mut state) = StandardAnalyticsSink
            .begin_request(context(), &stream)
            .await
            .unwrap();
        assert_eq!(ctx.stream_id(), Some("request-1"));
        let result = StandardAnalyticsSink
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
            StandardAnalyticsSink
                .consume_message(ctx.clone(), &stream, &mut state, Payload::new(bad), &stream)
                .await
                .is_err()
        );
        StandardAnalyticsSink
            .end_request(ctx, &stream, &result, state)
            .await;
    }
}
