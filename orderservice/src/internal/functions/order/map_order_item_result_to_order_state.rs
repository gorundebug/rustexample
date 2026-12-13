use chrono::Utc;

use servicelib::{
    MessageContext,
    operators::MapFunction,
    runtime::{
        common::Stream,
        environment::{ServiceEnvironment, RuntimeResult},
    },
};

use example_model::types::OrderItemResult;
use crate::internal::types::OrderState;

#[derive(Default)]
pub struct MapOrderItemResultToOrderState;

impl MapFunction<OrderItemResult, OrderState> for MapOrderItemResultToOrderState {
    async fn map(
        &self,
        context: MessageContext,
        _stream: &dyn Stream,
        value: &OrderItemResult,
        out: &impl servicelib::runtime::collector::Collect<OrderState>,
    ) {
        let status = if value.reserved {
            "CONFIRMED"
        } else {
            "PARTIALLY_CONFIRMED"
        };
        out.collect(
            context,
            OrderState {
                order_id: value.order_id.clone(),
                status: status.to_owned(),
                confirmed_items: vec![value.clone()],
                total_amount: 0.0,
                processed_at: Utc::now(),
            },
        )
        .await;
    }
}

#[derive(Default)]
pub struct MapOrderItemResultToOrderStateDependencies {}

pub async fn make_map_order_item_result_to_order_state(
    _context: MessageContext,
    _config: servicelib::runtime::config::MapStreamConfig,
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<MapOrderItemResultToOrderStateDependencies>,
) -> RuntimeResult<MapOrderItemResultToOrderState> {
    Ok(MapOrderItemResultToOrderState)
}
