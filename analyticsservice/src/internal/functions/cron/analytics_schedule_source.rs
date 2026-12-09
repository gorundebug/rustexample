use async_trait::async_trait;

use servicelib::{
    Collector, MessageContext, ScheduleEndpointFunction, ScheduleTrigger,
    runtime::{
        environment::{RuntimeEnvironment, RuntimeResult},
    },
};

#[derive(Clone, Default)]
pub struct AnalyticsScheduleSource;

#[async_trait]
impl ScheduleEndpointFunction<String> for AnalyticsScheduleSource {
    async fn on_trigger(
        &self,
        context: MessageContext,
        trigger: ScheduleTrigger,
        out: &Collector<String>,
    ) {
        out.collect(context, trigger.trigger_id).await;
    }
}

#[derive(Default)]
pub struct AnalyticsScheduleSourceDependencies {}

pub async fn make_analytics_schedule_source(
    _context: MessageContext,
    _environment: RuntimeEnvironment,
    _dependencies: Option<AnalyticsScheduleSourceDependencies>,
) -> RuntimeResult<AnalyticsScheduleSource> {
    Ok(AnalyticsScheduleSource)
}
