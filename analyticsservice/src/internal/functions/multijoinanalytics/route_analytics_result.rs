use servicelib::{
    MessageContext,
    operators::BuildSwitchFunction,
    runtime::environment::{RuntimeResult, ServiceEnvironment},
};

use crate::internal::types::AnalyticsResult;

/// Route analytics results with a total of at least 50 to the first branch and all others to the
/// second branch.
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
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_high_value_at_threshold() {
        assert_eq!(
            RouteAnalyticsResult.select(&AnalyticsResult {
                key: "high".into(),
                total: 50,
                kind: "multi".into()
            }),
            0
        );
        assert_eq!(
            RouteAnalyticsResult.select(&AnalyticsResult {
                key: "low".into(),
                total: 49,
                kind: "multi".into()
            }),
            1
        );
    }
}
