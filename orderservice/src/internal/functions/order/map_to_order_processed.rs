use servicelib::{
    MessageContext,
    operators::MapFunction,
    runtime::{
        common::RuntimeStream,
        environment::{RuntimeEnvironment, RuntimeResult},
    },
};

use example_model::types::OrderProcessed;
use crate::internal::types::OrderState;

#[derive(Default)]
pub struct MapToOrderProcessed;

impl MapFunction<OrderState, OrderProcessed> for MapToOrderProcessed {
    async fn map(
        &self,
        context: MessageContext,
        _stream: &dyn RuntimeStream,
        value: &OrderState,
        out: &impl servicelib::runtime::collector::Collect<OrderProcessed>,
    ) {
        let confirmed_items = value
            .confirmed_items
            .iter()
            .filter(|item| item.reserved)
            .count();
        out.collect(
            context,
            OrderProcessed {
                order_id: value.order_id.clone(),
                status: value.status.clone(),
                processed_at: value.processed_at.to_rfc3339(),
                total_items: value.confirmed_items.len(),
                confirmed_items,
                failure_reason: if value.status == "CONFIRMED" {
                    String::new()
                } else {
                    value.status.clone()
                },
            },
        )
        .await;
    }
}

#[derive(Default)]
pub struct MapToOrderProcessedDependencies {}

pub async fn make_map_to_order_processed(
    _context: MessageContext,
    _config: servicelib::runtime::config::MapStreamConfig,
    _environment: RuntimeEnvironment,
    _dependencies: Option<MapToOrderProcessedDependencies>,
) -> RuntimeResult<MapToOrderProcessed> {
    Ok(MapToOrderProcessed)
}
