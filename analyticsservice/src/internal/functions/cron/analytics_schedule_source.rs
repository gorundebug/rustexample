use async_trait::async_trait;

use servicelib::{
    MessageContext, ScheduleEndpointFunction, ScheduleTrigger,
    runtime::{
        environment::{ServiceEnvironment, RuntimeResult},
        datasource::StreamContext,
        schedule::HandlerResult,
    },
};

#[derive(Clone, Default)]
pub struct AnalyticsScheduleSource;

#[async_trait]
impl ScheduleEndpointFunction<(), String, (), String> for AnalyticsScheduleSource {
    async fn begin_request(
        &self, context: MessageContext, _stream: StreamContext<String, (), String>,
    ) -> HandlerResult<(MessageContext, ())> {
        Ok((context, ()))
    }

    async fn consume_message(
        &self,
        context: MessageContext,
        stream: StreamContext<String, (), String>,
        _state: &mut (),
        trigger: ScheduleTrigger,
    ) -> HandlerResult {
        stream.collect(context, trigger.trigger_id).await;
        Ok(())
    }

    async fn end_request(
        &self, _context: MessageContext, _stream: StreamContext<String, (), String>,
        _result: &HandlerResult, _state: &mut (),
    ) -> HandlerResult {
        Ok(())
    }
}

#[derive(Default)]
pub struct AnalyticsScheduleSourceDependencies {}

pub async fn make_analytics_schedule_source(
    _context: MessageContext,
    _config: servicelib::runtime::config::CronEndpointConfig,
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<AnalyticsScheduleSourceDependencies>,
) -> RuntimeResult<AnalyticsScheduleSource> {
    Ok(AnalyticsScheduleSource)
}
