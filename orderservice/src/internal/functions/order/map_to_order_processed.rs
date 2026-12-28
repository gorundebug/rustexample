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

/// Create an OrderProcessed event from each order result or timeout.
/// Give each result a deterministic event ID derived from the order ID, result kind and sorted
/// item IDs. The same logical result retains its identity on replay.
/// Preserve the order ID, status, and processing time. Count all item results and reserved items;
/// for unsuccessful orders use the final status as the failure reason.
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

    async fn event(status: &str, item_ids: &[&str]) -> OrderProcessed {
        let state = OrderState {
            order_id: "order-1".into(),
            status: status.into(),
            confirmed_items: item_ids
                .iter()
                .map(|item_id| example_model::types::OrderItemResult {
                    item_id: (*item_id).into(),
                    reserved: true,
                    ..Default::default()
                })
                .collect(),
            total_amount: 0.0,
            processed_at: chrono::Utc::now(),
        };
        let out = Recording::default();
        MapToOrderProcessed
            .map(context(), &stream(), &state, &out)
            .await;
        out.take().remove(0)
    }

    #[tokio::test]
    async fn confirmed_order_keeps_its_event_id_on_replay() {
        let first = event("CONFIRMED", &["item-2", "item-1"]).await;
        let replay = event("CONFIRMED", &["item-1", "item-2"]).await;
        assert_eq!(first.event_id, "7:order-15:items6:item-16:item-2");
        assert_eq!(replay.event_id, first.event_id);
        assert_eq!((first.total_items, first.confirmed_items), (2, 2));
        assert_eq!(first.failure_reason, "");
    }

    #[tokio::test]
    async fn timeout_is_a_different_result_of_the_same_order() {
        let timeout = event("TIMED_OUT", &[]).await;
        assert_eq!(timeout.event_id, "7:order-17:timeout");
        assert_eq!((timeout.total_items, timeout.confirmed_items), (0, 0));
        assert_eq!(timeout.failure_reason, "TIMED_OUT");
    }
}
