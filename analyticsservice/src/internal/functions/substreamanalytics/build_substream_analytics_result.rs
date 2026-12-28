use servicelib::{
    MessageContext,
    operators::MapFunction,
    runtime::{
        common::Stream,
        environment::{RuntimeResult, ServiceEnvironment},
    },
};

use crate::internal::types::{AnalyticsEvent, AnalyticsResult};

/// Return a substream analytics result that keeps the event key and has twice the event value as
/// its total.
#[derive(Clone, Default)]
pub struct BuildSubstreamAnalyticsResult;

impl MapFunction<AnalyticsEvent, AnalyticsResult> for BuildSubstreamAnalyticsResult {
    async fn map(
        &self,
        context: MessageContext,
        _stream: &dyn Stream,
        value: &AnalyticsEvent,
        out: &impl servicelib::runtime::collector::Collect<AnalyticsResult>,
    ) {
        out.collect(
            context,
            AnalyticsResult {
                key: value.key.clone(),
                total: value.value * 2,
                kind: "substream".into(),
            },
        )
        .await;
    }
}

#[derive(Default)]
pub struct BuildSubstreamAnalyticsResultDependencies {}

pub async fn make_build_substream_analytics_result(
    _context: MessageContext,
    _config: servicelib::runtime::config::MapStreamConfig,
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<BuildSubstreamAnalyticsResultDependencies>,
) -> RuntimeResult<BuildSubstreamAnalyticsResult> {
    Ok(BuildSubstreamAnalyticsResult)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal::functions::test_support::*;

    #[tokio::test]
    async fn doubles_value_and_preserves_identity() {
        let input = AnalyticsEvent {
            key: "substream".into(),
            value: 7,
            kind: "input".into(),
        };
        let out = Recording::default();
        BuildSubstreamAnalyticsResult
            .map(context(), &stream(), &input, &out)
            .await;
        let results = out.take();
        assert_eq!(results.len(), 1);
        assert_eq!(
            (&results[0].key[..], results[0].total, &results[0].kind[..]),
            ("substream", 14, "substream")
        );
        assert_eq!(input.value, 7);
    }
}
