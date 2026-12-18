use servicelib::{
    MessageContext,
    operators::MapFunction,
    runtime::{
        common::Stream,
        environment::{ServiceEnvironment, RuntimeResult},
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
        _stream: &dyn Stream,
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
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<MapToOrderProcessedDependencies>,
) -> RuntimeResult<MapToOrderProcessed> {
    Ok(MapToOrderProcessed)
}

#[cfg(test)]
#[path = "../test_support.rs"]
mod test_support;

#[cfg(test)]
mod tests {
    use super::*;
    use super::test_support::*;

    #[tokio::test]
    async fn counts_confirmed_items_and_keeps_failure_reason() {
        let state = OrderState { order_id: "order-1".into(), status: "PARTIALLY_CONFIRMED".into(), confirmed_items: vec![
            example_model::types::OrderItemResult { reserved: true, ..Default::default() },
            example_model::types::OrderItemResult { reserved: false, ..Default::default() },
        ], total_amount: 12.5, processed_at: chrono::Utc::now() };
        let out = Recording::default();
        MapToOrderProcessed.map(context(), &stream(), &state, &out).await;
        let results = out.take();
        assert_eq!(results.len(), 1);
        assert_eq!((&results[0].order_id[..], &results[0].status[..]), ("order-1", "PARTIALLY_CONFIRMED"));
        assert_eq!((results[0].total_items, results[0].confirmed_items), (2, 1));
        assert_eq!(results[0].failure_reason, "PARTIALLY_CONFIRMED");
        assert_eq!(results[0].processed_at, state.processed_at.to_rfc3339());
    }
}
