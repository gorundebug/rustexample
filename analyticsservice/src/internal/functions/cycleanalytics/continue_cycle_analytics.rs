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
pub struct ContinueCycleAnalytics;

impl FilterFunction<AnalyticsEvent> for ContinueCycleAnalytics {
    async fn filter(
        &self,
        _context: MessageContext,
        _stream: &dyn Stream,
        value: &AnalyticsEvent,
    ) -> bool {
        value.value < 3
    }
}

#[derive(Default)]
pub struct ContinueCycleAnalyticsDependencies {}

pub async fn make_continue_cycle_analytics(
    _context: MessageContext,
    _config: servicelib::runtime::config::FilterStreamConfig,
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<ContinueCycleAnalyticsDependencies>,
) -> RuntimeResult<ContinueCycleAnalytics> {
    Ok(ContinueCycleAnalytics)
}
