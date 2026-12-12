use servicelib::{
    MessageContext,
    operators::FlatMapFunction,
    runtime::{
        common::RuntimeStream,
        environment::{RuntimeEnvironment, RuntimeResult},
    },
};

use example_model::types::OrderItem;
use crate::internal::types::Order;

#[derive(Default)]
pub struct ProcessOrderItems;

impl FlatMapFunction<Order, OrderItem> for ProcessOrderItems {
    async fn flat_map(
        &self,
        context: MessageContext,
        _stream: &dyn RuntimeStream,
        value: &Order,
        out: &impl servicelib::runtime::collector::Collect<OrderItem>,
    ) {
        for item in &value.items {
            let mut item = item.clone();
            item.order_id.clone_from(&value.id);
            out.collect(context.clone(), item).await;
        }
    }
}

#[derive(Default)]
pub struct ProcessOrderItemsDependencies {}

pub async fn make_process_order_items(
    _context: MessageContext,
    _config: servicelib::runtime::config::FlatMapStreamConfig,
    _environment: RuntimeEnvironment,
    _dependencies: Option<ProcessOrderItemsDependencies>,
) -> RuntimeResult<ProcessOrderItems> {
    Ok(ProcessOrderItems)
}
