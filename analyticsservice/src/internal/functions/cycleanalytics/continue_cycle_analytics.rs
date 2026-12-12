use servicelib::{
    MessageContext,
    operators::FilterFunction,
    runtime::{
        common::RuntimeStream,
        environment::{RuntimeEnvironment, RuntimeResult},
    },
};

use crate::internal::types::AnalyticsEvent;

#[derive(Clone, Default)]
pub struct ContinueCycleAnalytics;

impl FilterFunction<AnalyticsEvent> for ContinueCycleAnalytics {
    async fn filter(
        &self,
        _context: MessageContext,
        _stream: &dyn RuntimeStream,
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
    _environment: RuntimeEnvironment,
    _dependencies: Option<ContinueCycleAnalyticsDependencies>,
) -> RuntimeResult<ContinueCycleAnalytics> {
    Ok(ContinueCycleAnalytics)
}
