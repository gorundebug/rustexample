use std::collections::{HashSet, VecDeque};
use std::sync::{Arc, Mutex};

use servicelib::{
    MessageContext,
    operators::ProcessFunction,
    runtime::{
        common::Stream,
        environment::{
            RuntimeResult, ServiceEnvironment,
            metrics::{Int64Counter, Labels, Metrics},
        },
    },
};

use example_model::types::OrderProcessed;

/// Count successful and unsuccessful order result events using the event ID to recognize
/// redelivery, then return every event unchanged for acknowledgement.
///
/// Identities are kept in a local FIFO window of 65536; eviction, restart or partition
/// reassignment may recount older events.
pub struct CountOrderProcessed {
    counters: Arc<Counters>,
}

struct Counters {
    successful: Int64Counter,
    unsuccessful: Int64Counter,
    seen: Mutex<(HashSet<String>, VecDeque<String>)>,
}

impl CountOrderProcessed {
    fn new(metrics: &Metrics) -> RuntimeResult<Self> {
        let scope = metrics.scope("analytics", Labels::new());
        let counter = |result: &str| {
            scope.counter(
                "orders_total",
                "Distinct order result events observed by result (recent ID window)",
                Labels::from([("result".to_owned(), result.to_owned())]),
            )
        };
        Ok(Self {
            counters: Arc::new(Counters {
                successful: counter("successful")?,
                unsuccessful: counter("unsuccessful")?,
                seen: Mutex::default(),
            }),
        })
    }
}

impl ProcessFunction<OrderProcessed, OrderProcessed, String> for CountOrderProcessed {
    async fn process(
        &self,
        context: MessageContext,
        _stream: &dyn Stream,
        value: &OrderProcessed,
        out: &impl servicelib::runtime::collector::Collect<OrderProcessed>,
        _error: &impl servicelib::runtime::collector::Collect<String>,
    ) {
        {
            let mut recent = self
                .counters
                .seen
                .lock()
                .expect("analytics deduplication lock");
            let (seen, order) = &mut *recent;
            if seen.insert(value.event_id.clone()) {
                if order.len() == 65536
                    && let Some(oldest) = order.pop_front()
                {
                    seen.remove(&oldest);
                }
                order.push_back(value.event_id.clone());
                let counter = if value.status == "CONFIRMED" {
                    &self.counters.successful
                } else {
                    &self.counters.unsuccessful
                };
                counter.inc();
            }
        }
        out.collect(context, value.clone()).await;
    }
}

#[derive(Default)]
pub struct CountOrderProcessedDependencies {}

pub async fn make_count_order_processed(
    _context: MessageContext,
    _config: servicelib::runtime::config::ProcessStreamConfig,
    environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<CountOrderProcessedDependencies>,
) -> RuntimeResult<CountOrderProcessed> {
    CountOrderProcessed::new(environment.metrics())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal::functions::test_support::*;

    #[tokio::test]
    async fn counts_confirmed_and_failed_orders_and_forwards_them() {
        let metrics = Metrics::default();
        let function = CountOrderProcessed::new(&metrics).unwrap();
        let out = Recording::default();
        let errors = Recording::default();
        let stream = stream();
        let confirmed = OrderProcessed {
            order_id: "order-1".into(),
            event_id: "order-1-item-a".into(),
            status: "CONFIRMED".into(),
            total_items: 1,
            confirmed_items: 1,
            ..Default::default()
        };
        let failed = OrderProcessed {
            order_id: "order-1".into(),
            event_id: "order-1-item-b".into(),
            status: "FAILED".into(),
            total_items: 1,
            confirmed_items: 0,
            ..Default::default()
        };
        function
            .process(context(), &stream, &confirmed, &out, &errors)
            .await;
        function
            .process(context(), &stream, &failed, &out, &errors)
            .await;
        function
            .process(context(), &stream, &confirmed, &out, &errors)
            .await;
        let results = out.take();
        assert_eq!(results.len(), 3);
        assert_eq!(
            (&results[0].order_id[..], &results[0].status[..]),
            ("order-1", "CONFIRMED")
        );
        assert_eq!(
            (&results[1].order_id[..], &results[1].status[..]),
            ("order-1", "FAILED")
        );
        // The redelivered first event is forwarded but not counted again.
        let exported = metrics.render_prometheus();
        for result in ["successful", "unsuccessful"] {
            assert!(
                exported.contains(&format!("analytics_orders_total{{result=\"{result}\"}} 1")),
                "{exported}"
            );
        }
        assert!(errors.take().is_empty());
    }
}
