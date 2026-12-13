use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use servicelib::{
    MessageContext,
    operators::ProcessFunction,
    runtime::{
        common::Stream,
        environment::{ServiceEnvironment, RuntimeResult},
    },
};

use example_model::types::OrderProcessed;

#[derive(Default)]
pub struct CountOrderProcessed {
    counters: Arc<Counters>,
}

#[derive(Default)]
struct Counters {
    successful: AtomicU64,
    unsuccessful: AtomicU64,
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
        let counter = if value.status == "CONFIRMED" {
            &self.counters.successful
        } else {
            &self.counters.unsuccessful
        };
        counter.fetch_add(1, Ordering::Relaxed);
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
