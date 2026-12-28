use servicelib::{
    MessageContext,
    operators::FilterFunction,
    runtime::{
        common::Stream,
        environment::{RuntimeResult, ServiceEnvironment},
    },
};

use crate::internal::types::AnalyticsEvent;

/// Keep intermediate analytics events whose cycle counter is below three.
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal::functions::test_support::*;

    #[tokio::test]
    async fn respects_cycle_limit() {
        let stream = stream();
        let mut event = AnalyticsEvent {
            key: "cycle".into(),
            value: 2,
            kind: "cycle".into(),
        };
        assert!(
            ContinueCycleAnalytics
                .filter(context(), &stream, &event)
                .await
        );
        event.value = 3;
        assert!(
            !ContinueCycleAnalytics
                .filter(context(), &stream, &event)
                .await
        );
    }
}
