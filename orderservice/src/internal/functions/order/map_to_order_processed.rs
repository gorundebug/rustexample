use servicelib::{
    MessageContext,
    operators::MapFunction,
    runtime::{
        common::Stream,
        environment::{RuntimeResult, ServiceEnvironment},
    },
};

use crate::internal::types::OrderState;
use example_model::types::OrderProcessed;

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
        let mut item_ids: Vec<&str> = value
            .confirmed_items
            .iter()
            .map(|item| item.item_id.as_str())
            .collect();
        item_ids.sort_unstable();
        let kind = if value.status == "TIMED_OUT" {
            "timeout"
        } else {
            "items"
        };
        let event_id = std::iter::once(value.order_id.as_str())
            .chain(std::iter::once(kind))
            .chain(item_ids)
            .map(|part| format!("{}:{}", part.len(), part))
            .collect::<String>();
        out.collect(
            context,
            OrderProcessed {
                order_id: value.order_id.clone(),
                event_id,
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
mod tests {
    use super::*;
    use crate::internal::functions::test_support::*;

    #[tokio::test]
    async fn counts_confirmed_items_and_keeps_failure_reason() {
        let state = OrderState {
            order_id: "order-1".into(),
            status: "PARTIALLY_CONFIRMED".into(),
            confirmed_items: vec![
                example_model::types::OrderItemResult {
                    item_id: "one".into(),
                    reserved: true,
                    ..Default::default()
                },
                example_model::types::OrderItemResult {
                    item_id: "two".into(),
                    reserved: false,
                    ..Default::default()
                },
            ],
            total_amount: 12.5,
            processed_at: chrono::Utc::now(),
        };
        let out = Recording::default();
        MapToOrderProcessed
            .map(context(), &stream(), &state, &out)
            .await;
        let results = out.take();
        assert_eq!(results.len(), 1);
        assert_eq!(
            (&results[0].order_id[..], &results[0].status[..]),
            ("order-1", "PARTIALLY_CONFIRMED")
        );
        assert_eq!((results[0].total_items, results[0].confirmed_items), (2, 1));
        assert_eq!(results[0].event_id, "7:order-15:items3:one3:two");
        assert_eq!(results[0].failure_reason, "PARTIALLY_CONFIRMED");
        assert_eq!(results[0].processed_at, state.processed_at.to_rfc3339());
    }
}
