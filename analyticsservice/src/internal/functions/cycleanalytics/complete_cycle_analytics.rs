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

#[cfg(test)]
#[path = "../test_support.rs"]
mod test_support;

#[cfg(test)]
mod tests {
    use super::*;
    use super::test_support::*;

    #[tokio::test]
    async fn respects_cycle_limit() {
        let stream = stream();
        let mut event = AnalyticsEvent { key: "cycle".into(), value: 2, kind: "cycle".into() };
        assert_eq!(CompleteCycleAnalytics.filter(context(), &stream, &event).await, false);
        event.value = 3;
        assert_eq!(CompleteCycleAnalytics.filter(context(), &stream, &event).await, true);
    }
}
