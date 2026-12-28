use servicelib::{
    MessageContext,
    operators::{MultiJoinFunction, downcast_join_values},
    runtime::{
        common::Stream,
        environment::{RuntimeResult, ServiceEnvironment},
        store::JoinValues,
    },
};

use crate::internal::types::{AnalyticsEvent, AnalyticsResult};

/// Combine matching order, payment, and shipment analytics events.
#[derive(Clone, Default)]
pub struct MultiJoinAnalyticsEvents;
impl MultiJoinFunction<String, AnalyticsResult> for MultiJoinAnalyticsEvents {
    async fn multi_join(
        &self,
        context: MessageContext,
        _stream: &dyn Stream,
        key: String,
        values: JoinValues,
        out: &impl servicelib::runtime::collector::Collect<AnalyticsResult>,
        error: Option<servicelib::runtime::environment::RuntimeError>,
    ) -> bool {
        if let Some(error) = error {
            tracing::error!(
                error = &error as &(dyn std::error::Error + 'static),
                "join of analytics events failed"
            );
            return false;
        }
        if values.len() != 3 {
            return false;
        }
        let orders = downcast_join_values::<AnalyticsEvent>(&values, 0);
        let payments = downcast_join_values::<AnalyticsEvent>(&values, 1);
        let shipments = downcast_join_values::<AnalyticsEvent>(&values, 2);
        let (Some(order), Some(payment), Some(shipment)) =
            (orders.first(), payments.first(), shipments.first())
        else {
            return false;
        };
        out.collect(
            context,
            AnalyticsResult {
                key,
                total: order.value + payment.value + shipment.value,
                kind: "multi".to_owned(),
            },
        )
        .await;
        true
    }
}
#[derive(Default)]
pub struct MultiJoinAnalyticsEventsDependencies {}

pub async fn make_multi_join_analytics_events(
    _context: MessageContext,
    _config: servicelib::runtime::config::MultiJoinStreamConfig,
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<MultiJoinAnalyticsEventsDependencies>,
) -> RuntimeResult<MultiJoinAnalyticsEvents> {
    Ok(MultiJoinAnalyticsEvents)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal::functions::test_support::*;

    use servicelib::runtime::store::DynValue;
    use std::sync::Arc;

    #[tokio::test]
    async fn waits_for_three_sides() {
        let out = Recording::default();
        let stream = stream();
        let group = |value, kind: &str| -> Vec<DynValue> {
            vec![Arc::new(AnalyticsEvent {
                key: "order-1".into(),
                value,
                kind: kind.into(),
            })]
        };
        let orders = group(10, "order");
        let payments = group(20, "payment");
        let shipments = group(30, "shipment");
        assert!(
            !MultiJoinAnalyticsEvents
                .multi_join(
                    context(),
                    &stream,
                    "order-1".into(),
                    vec![orders.clone(), payments.clone()],
                    &out,
                    None
                )
                .await
        );
        assert!(out.take().is_empty());
        assert!(
            MultiJoinAnalyticsEvents
                .multi_join(
                    context(),
                    &stream,
                    "order-1".into(),
                    vec![orders, payments, shipments],
                    &out,
                    None
                )
                .await
        );
        let results = out.take();
        assert_eq!(results.len(), 1);
        assert_eq!(
            (&results[0].key[..], results[0].total, &results[0].kind[..]),
            ("order-1", 60, "multi")
        );
    }

    #[tokio::test]
    async fn logs_a_storage_failure_and_emits_nothing() {
        let out = Recording::default();
        let errors = RecordedErrors::default();
        let _subscriber = tracing::subscriber::set_default(errors.clone());
        let failure = servicelib::runtime::environment::RuntimeError::InvalidConfiguration(
            "join storage is unavailable".into(),
        );
        let expected = failure.to_string();
        assert!(
            !MultiJoinAnalyticsEvents
                .multi_join(
                    context(),
                    &stream(),
                    "order-1".into(),
                    vec![],
                    &out,
                    Some(failure)
                )
                .await
        );
        assert!(out.take().is_empty());
        assert_eq!(errors.take(), [expected]);
    }
}
