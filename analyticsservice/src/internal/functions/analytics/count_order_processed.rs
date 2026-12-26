use std::collections::{HashSet, VecDeque};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicU64, Ordering},
};

use servicelib::{
    MessageContext,
    operators::ProcessFunction,
    runtime::{
        common::Stream,
        environment::{RuntimeResult, ServiceEnvironment},
    },
};

use example_model::types::OrderProcessed;

/// Count distinct result events within a 65536-ID instance-local FIFO window.
/// Eviction, restart or partition reassignment may recount older events.
#[derive(Default)]
pub struct CountOrderProcessed {
    counters: Arc<Counters>,
}

#[derive(Default)]
struct Counters {
    successful: AtomicU64,
    unsuccessful: AtomicU64,
    seen: Mutex<(HashSet<String>, VecDeque<String>)>,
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
                counter.fetch_add(1, Ordering::Relaxed);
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
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<CountOrderProcessedDependencies>,
) -> RuntimeResult<CountOrderProcessed> {
    Ok(CountOrderProcessed::default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal::functions::test_support::*;

    #[tokio::test]
    async fn counts_confirmed_and_failed_orders_and_forwards_them() {
        let function = CountOrderProcessed::default();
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
        assert_eq!(function.counters.successful.load(Ordering::Relaxed), 1);
        assert_eq!(function.counters.unsuccessful.load(Ordering::Relaxed), 1);
        assert!(errors.take().is_empty());
    }
}
