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

use crate::internal::types::AnalyticsResult;

#[derive(Clone, Default)]
pub struct HighValueAnalyticsSink;
#[async_trait]
impl EndpointHandler<(), AnalyticsResult, String> for HighValueAnalyticsSink {
    fn get_stream_id(&self, _context: &MessageContext, value: &AnalyticsResult) -> String {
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
