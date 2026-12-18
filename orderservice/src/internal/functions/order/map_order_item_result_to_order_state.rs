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

#[cfg(test)]
#[path = "../test_support.rs"]
mod test_support;

#[cfg(test)]
mod tests {
    use super::*;
    use super::test_support::*;

    #[tokio::test]
    async fn maps_reservation_outcome_and_preserves_result() {
        let out = Recording::default();
        for (reserved, expected) in [(true, "CONFIRMED"), (false, "PARTIALLY_CONFIRMED")] {
            let item = OrderItemResult { order_id: "order-1".into(), item_id: "item-1".into(), reserved, ..Default::default() };
            MapOrderItemResultToOrderState.map(context(), &stream(), &item, &out).await;
            let results = out.take();
            assert_eq!(results.len(), 1);
            assert_eq!((&results[0].order_id[..], &results[0].status[..]), ("order-1", expected));
            assert_eq!(results[0].confirmed_items[0].item_id, item.item_id);
            assert_eq!(results[0].confirmed_items[0].reserved, reserved);
        }
    }
}
