use servicelib::{
    MessageContext,
    operators::BuildSwitchFunction,
    runtime::{
        environment::{ServiceEnvironment, RuntimeResult},
    },
};

use crate::internal::types::AnalyticsResult;

#[derive(Clone, Default)]
pub struct RouteAnalyticsResult;
impl BuildSwitchFunction<AnalyticsResult> for RouteAnalyticsResult {
    fn select(&self, value: &AnalyticsResult) -> usize {
        if value.total >= 50 { 0 } else { 1 }
    }
}
#[derive(Default)]
pub struct RouteAnalyticsResultDependencies {}

pub async fn make_route_analytics_result(
    _context: MessageContext,
    _config: servicelib::runtime::config::CaseStreamConfig,
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<RouteAnalyticsResultDependencies>,
) -> RuntimeResult<RouteAnalyticsResult> {
    Ok(RouteAnalyticsResult)
}
