use servicelib::{
    MessageContext,
    operators::MapFunction,
    runtime::{
        common::Stream,
        environment::{ServiceEnvironment, RuntimeResult},
    },
};

use crate::internal::types::{AnalyticsEvent, AnalyticsResult};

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
