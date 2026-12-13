use chrono::Utc;

use servicelib::{
    MessageContext,
    operators::MapFunction,
    runtime::{
        common::Stream,
        environment::{ServiceEnvironment, RuntimeResult},
    },
};

use crate::internal::types::{Order, OrderState};

#[derive(Default)]
pub struct MapToOrderState;

impl MapFunction<Order, OrderState> for MapToOrderState {
    async fn map(
        &self,
        context: MessageContext,
        _stream: &dyn Stream,
        value: &Order,
        out: &impl servicelib::runtime::collector::Collect<OrderState>,
    ) {
        out.collect(
            context,
            OrderState {
                order_id: value.id.clone(),
                status: "TIMED_OUT".to_owned(),
                confirmed_items: Vec::new(),
                total_amount: value.total_amount,
                processed_at: Utc::now(),
            },
        )
        .await;
    }
}

#[derive(Default)]
pub struct MapToOrderStateDependencies {}

pub async fn make_map_to_order_state(
    _context: MessageContext,
    _config: servicelib::runtime::config::MapStreamConfig,
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<MapToOrderStateDependencies>,
) -> RuntimeResult<MapToOrderState> {
    Ok(MapToOrderState)
}
