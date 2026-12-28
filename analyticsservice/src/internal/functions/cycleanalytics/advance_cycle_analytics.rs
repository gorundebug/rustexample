use servicelib::{
    MessageContext,
    operators::MapFunction,
    runtime::{
        common::Stream,
        environment::{RuntimeResult, ServiceEnvironment},
    },
};

use crate::internal::types::AnalyticsEvent;

/// Increment the cycle counter while preserving the analytics event identity.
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal::functions::test_support::*;

    #[tokio::test]
    async fn advances_without_mutating_input() {
        let out = Recording::default();
        let value = AnalyticsEvent {
            key: "cycle".into(),
            value: 1,
            kind: "cycle".into(),
        };
        AdvanceCycleAnalytics
            .map(context(), &stream(), &value, &out)
            .await;
        let results = out.take();
        assert_eq!(results.len(), 1);
        assert_eq!(
            (&results[0].key[..], results[0].value, &results[0].kind[..]),
            ("cycle", 2, "cycle")
        );
        assert_eq!(value.value, 1);
    }
}
