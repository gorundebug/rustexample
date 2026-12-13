use servicelib::{
    MessageContext,
    operators::JoinFunction,
    runtime::{
        common::Stream,
        environment::{ServiceEnvironment, RuntimeResult},
    },
};

use crate::internal::types::{AnalyticsEvent, AnalyticsResult};

#[derive(Clone, Default)]
pub struct JoinOrderPaymentAnalytics;

impl JoinFunction<String, AnalyticsEvent, AnalyticsEvent, AnalyticsResult>
    for JoinOrderPaymentAnalytics
{
    async fn join(
        &self,
        context: MessageContext,
        _stream: &dyn Stream,
        key: String,
        left: Vec<AnalyticsEvent>,
        right: Vec<AnalyticsEvent>,
        out: &impl servicelib::runtime::collector::Collect<AnalyticsResult>,
    ) -> bool {
        let (Some(order), Some(payment)) = (left.first(), right.first()) else {
            return false;
        };
        out.collect(
            context,
            AnalyticsResult {
                key,
                total: order.value + payment.value,
                kind: "join".to_owned(),
            },
        )
        .await;
        true
    }
}

#[derive(Default)]
pub struct JoinOrderPaymentAnalyticsDependencies {}

pub async fn make_join_order_payment_analytics(
    _context: MessageContext,
    _config: servicelib::runtime::config::JoinStreamConfig,
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<JoinOrderPaymentAnalyticsDependencies>,
) -> RuntimeResult<JoinOrderPaymentAnalytics> {
    Ok(JoinOrderPaymentAnalytics)
}
