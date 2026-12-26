use servicelib::{
    MessageContext,
    operators::JoinFunction,
    runtime::{
        common::Stream,
        environment::{RuntimeResult, ServiceEnvironment},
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
        error: Option<servicelib::runtime::environment::RuntimeError>,
    ) -> bool {
        if error.is_some() {
            return false;
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal::functions::test_support::*;

    #[tokio::test]
    async fn waits_for_both_sides() {
        let out = Recording::default();
        let stream = stream();
        let orders = vec![AnalyticsEvent {
            key: "order-1".into(),
            value: 10,
            kind: "order".into(),
        }];
        let payments = vec![AnalyticsEvent {
            key: "order-1".into(),
            value: 20,
            kind: "payment".into(),
        }];
        assert!(
            !JoinOrderPaymentAnalytics
                .join(
                    context(),
                    &stream,
                    "order-1".into(),
                    orders.clone(),
                    vec![],
                    &out,
                    None
                )
                .await
        );
        assert!(out.take().is_empty());
        assert!(
            JoinOrderPaymentAnalytics
                .join(
                    context(),
                    &stream,
                    "order-1".into(),
                    orders,
                    payments,
                    &out,
                    None
                )
                .await
        );
        let results = out.take();
        assert_eq!(results.len(), 1);
        assert_eq!(
            (&results[0].key[..], results[0].total, &results[0].kind[..]),
            ("order-1", 30, "join")
        );
    }
}
