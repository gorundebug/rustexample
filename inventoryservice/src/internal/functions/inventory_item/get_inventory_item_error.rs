use servicelib::{
    MessageContext,
    operators::map::MapFunction,
    runtime::{
        common::Stream,
        environment::{RuntimeResult, ServiceEnvironment},
    },
};

use crate::internal::types::InventoryFailure;
use example_model::types::OrderItemResult;
/// When inventory processing fails, return an OUT_OF_STOCK result with the available quantity
/// reported by the inventory check.
/// Preserve the order and item identity, requested quantity and unit price, and add the message
/// that inventory is out of stock.
pub struct GetInventoryItemError;

impl MapFunction<InventoryFailure, OrderItemResult> for GetInventoryItemError {
    async fn map(
        &self,
        context: MessageContext,
        _stream: &dyn Stream,
        value: &InventoryFailure,
        out: &impl servicelib::runtime::collector::Collect<OrderItemResult>,
    ) {
        let item = &value.item;
        out.collect(
            context,
            OrderItemResult {
                order_id: item.order_id.clone(),
                item_id: item.item_id.clone(),
                sku: item.sku.clone(),
                requested_qty: item.quantity,
                available_qty: value.available_qty,
                reserved: false,
                status: "OUT_OF_STOCK".to_owned(),
                unit_price: item.unit_price,
                error: "inventory is out of stock".to_owned(),
            },
        )
        .await;
    }
}

#[derive(Default)]
pub struct GetInventoryItemErrorDependencies {}

pub async fn make_get_inventory_item_error(
    _context: MessageContext,
    _config: servicelib::runtime::config::MapStreamConfig,
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<GetInventoryItemErrorDependencies>,
) -> RuntimeResult<GetInventoryItemError> {
    Ok(GetInventoryItemError)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal::functions::test_support::*;

    #[tokio::test]
    async fn preserves_request_identity_and_stock_failure() {
        let item = example_model::types::OrderItem {
            order_id: "order-1".into(),
            item_id: "item-1".into(),
            sku: "SKU-1".into(),
            quantity: 3,
            unit_price: 12.5,
        };
        let failure = InventoryFailure {
            item,
            available_qty: 2,
        };
        let out = Recording::default();
        GetInventoryItemError
            .map(context(), &stream(), &failure, &out)
            .await;
        let results = out.take();
        assert_eq!(results.len(), 1);
        let result = &results[0];
        assert_eq!(
            (&result.order_id[..], &result.item_id[..], &result.sku[..]),
            ("order-1", "item-1", "SKU-1")
        );
        assert_eq!(
            (result.requested_qty, result.available_qty, result.reserved),
            (3, 2, false)
        );
        assert_eq!(result.status, "OUT_OF_STOCK");
        assert_eq!(result.unit_price, 12.5);
        assert_eq!(result.error, "inventory is out of stock");
    }
}
