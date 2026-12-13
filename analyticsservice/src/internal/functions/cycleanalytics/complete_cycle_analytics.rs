use servicelib::{
    MessageContext,
    operators::FilterFunction,
    runtime::{
        common::Stream,
        environment::{ServiceEnvironment, RuntimeResult},
    },
};

use crate::internal::types::AnalyticsEvent;

#[derive(Clone, Default)]
pub struct CompleteCycleAnalytics;

impl FilterFunction<AnalyticsEvent> for CompleteCycleAnalytics {
    async fn filter(
        &self,
        _context: MessageContext,
        _stream: &dyn Stream,
        value: &AnalyticsEvent,
    ) -> bool {
        value.value >= 3
    }
}

#[derive(Default)]
pub struct CompleteCycleAnalyticsDependencies {}

pub async fn make_complete_cycle_analytics(
    _context: MessageContext,
    _config: servicelib::runtime::config::FilterStreamConfig,
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<CompleteCycleAnalyticsDependencies>,
) -> RuntimeResult<CompleteCycleAnalytics> {
    Ok(CompleteCycleAnalytics)
}
