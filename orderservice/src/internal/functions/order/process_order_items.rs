use servicelib::{
    MessageContext,
    operators::FlatMapFunction,
    runtime::{
        common::Stream,
        environment::{RuntimeResult, ServiceEnvironment},
    },
};

use crate::internal::types::Order;
use example_model::types::OrderItem;

/// Emit every order item independently for inventory processing.
/// Preserve each item's data and assign the parent order ID.
#[derive(Default)]
pub struct ProcessOrderItems;

impl FlatMapFunction<Order, OrderItem> for ProcessOrderItems {
    async fn flat_map(
        &self,
        context: MessageContext,
        _stream: &dyn Stream,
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
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<ProcessOrderItemsDependencies>,
) -> RuntimeResult<ProcessOrderItems> {
    Ok(ProcessOrderItems)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal::functions::test_support::*;

    #[tokio::test]
    async fn emits_independent_items_with_parent_order_id() {
        let input = Order {
            id: "order-1".into(),
            customer_id: "customer".into(),
            items: vec![
                OrderItem {
                    order_id: "old".into(),
                    item_id: "item-1".into(),
                    sku: "SKU".into(),
                    quantity: 2,
                    unit_price: 12.5,
                },
                OrderItem {
                    order_id: "old".into(),
                    item_id: "item-2".into(),
                    sku: "SKU-2".into(),
                    quantity: 3,
                    unit_price: 5.0,
                },
            ],
            total_amount: 40.0,
            created_at: chrono::Utc::now(),
            trace_id: String::new(),
        };
        let out = Recording::default();
        ProcessOrderItems
            .flat_map(context(), &stream(), &input, &out)
            .await;
        let results = out.take();
        assert_eq!(results.len(), 2);
        assert_eq!(
            (&results[0].order_id[..], &results[1].order_id[..]),
            ("order-1", "order-1")
        );
        assert_eq!(
            (&results[0].item_id[..], &results[1].item_id[..]),
            ("item-1", "item-2")
        );
        for (item, source) in results.iter().zip(&input.items) {
            assert_eq!(
                (&item.sku[..], item.quantity, item.unit_price),
                (&source.sku[..], source.quantity, source.unit_price)
            );
        }
        assert_eq!(input.items[0].order_id, "old");
    }
}
