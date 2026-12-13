use servicelib::{
    MessageContext,
    operators::MapFunction,
    runtime::{
        common::Stream,
        environment::{ServiceEnvironment, RuntimeResult},
    },
};

use crate::internal::types::AnalyticsEvent;

#[derive(Clone, Default)]
pub struct AdvanceCycleAnalytics;

impl MapFunction<AnalyticsEvent, AnalyticsEvent> for AdvanceCycleAnalytics {
    async fn map(
        &self,
        context: MessageContext,
        _stream: &dyn Stream,
        value: &AnalyticsEvent,
        out: &impl servicelib::runtime::collector::Collect<AnalyticsEvent>,
    ) {
        let mut next = value.clone();
        next.value += 1;
        out.collect(context, next).await;
    }
}

#[derive(Default)]
pub struct AdvanceCycleAnalyticsDependencies {}

pub async fn make_advance_cycle_analytics(
    _context: MessageContext,
    _config: servicelib::runtime::config::MapStreamConfig,
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<AdvanceCycleAnalyticsDependencies>,
) -> RuntimeResult<AdvanceCycleAnalytics> {
    Ok(AdvanceCycleAnalytics)
}
