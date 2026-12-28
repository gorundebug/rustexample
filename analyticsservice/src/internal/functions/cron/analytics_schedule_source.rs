use async_trait::async_trait;

use servicelib::{
    MessageContext, ScheduleEndpointFunction, ScheduleTrigger,
    runtime::{
        datasource::StreamContext,
        environment::{RuntimeResult, ServiceEnvironment},
        schedule::HandlerResult,
    },
};

/// Create an analytics job message for the local scheduled firing: the word analytics, the
/// schedule ID and the trigger ID, joined by colons.
#[derive(Clone, Default)]
pub struct AnalyticsScheduleSource;

#[async_trait]
impl ScheduleEndpointFunction<(), String, (), String> for AnalyticsScheduleSource {
    async fn begin_request(
        &self,
        context: MessageContext,
        _stream: StreamContext<String, (), String>,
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
        stream
            .collect(
                context,
                format!("analytics:{}:{}", trigger.schedule_id, trigger.trigger_id),
            )
            .await;
        Ok(())
    }

    async fn end_request(
        &self,
        _context: MessageContext,
        _stream: StreamContext<String, (), String>,
        _result: &HandlerResult,
        _state: &mut (),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal::functions::test_support::*;

    use servicelib::runtime::schedule::ScheduleBackend;
    use std::sync::Arc;

    #[tokio::test]
    async fn maps_schedule_identity_to_job() {
        let out = Arc::new(Recording::default());
        let stream = input(out.clone());
        let (ctx, mut state) = AnalyticsScheduleSource
            .begin_request(context(), stream.clone())
            .await
            .unwrap();
        let trigger = ScheduleTrigger {
            trigger_id: "trigger-1".into(),
            schedule_id: "analytics".into(),
            scheduled_at: std::time::SystemTime::UNIX_EPOCH.into(),
            fired_at: std::time::SystemTime::UNIX_EPOCH.into(),
            backend: ScheduleBackend::Local,
        };
        let result = AnalyticsScheduleSource
            .consume_message(ctx.clone(), stream.clone(), &mut state, trigger)
            .await;
        assert!(result.is_ok());
        AnalyticsScheduleSource
            .end_request(ctx, stream, &result, &mut state)
            .await
            .unwrap();
        assert_eq!(out.take(), vec!["analytics:analytics:trigger-1".to_owned()]);
    }
}
