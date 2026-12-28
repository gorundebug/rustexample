use servicelib::{
    MessageContext,
    operators::FilterFunction,
    runtime::{
        common::Stream,
        environment::{RuntimeResult, ServiceEnvironment},
    },
};

use crate::internal::types::AnalyticsEvent;

/// Keep the terminal analytics event once its cycle counter reaches three.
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
            !CompleteCycleAnalytics
                .filter(context(), &stream, &event)
                .await
        );
        event.value = 3;
        assert!(
            CompleteCycleAnalytics
                .filter(context(), &stream, &event)
                .await
        );
    }
}
