use std::{
    collections::HashMap,
    sync::atomic::{AtomicI32, Ordering},
};

use servicelib::{
    MessageContext,
    operators::process::ProcessFunction,
    runtime::{
        common::Stream,
        environment::{RuntimeResult, ServiceEnvironment},
    },
};

use crate::internal::types::InventoryFailure;
use example_model::types::{OrderItem, OrderItemResult};

/// Reserve the requested quantity without allowing concurrent orders to overdraw stock.
/// On success, return CONFIRMED with the requested quantity available. Otherwise return
/// OUT_OF_STOCK with the current available quantity.
/// Preserve the order and item identity, requested quantity, and unit price.
/// The example starts with SKU-001: 100, SKU-002: 50, and SKU-003: 25.
pub struct GetInventoryItemData {
    stock: HashMap<String, AtomicI32>,
}

impl Default for GetInventoryItemData {
    fn default() -> Self {
        Self {
            stock: HashMap::from([
                ("SKU-001".to_owned(), AtomicI32::new(100)),
                ("SKU-002".to_owned(), AtomicI32::new(50)),
                ("SKU-003".to_owned(), AtomicI32::new(25)),
            ]),
        }
    }
}
impl ProcessFunction<OrderItem, OrderItemResult, InventoryFailure> for GetInventoryItemData {
    async fn process(
        &self,
        context: MessageContext,
        _stream: &dyn Stream,
        value: &OrderItem,
        out: &impl servicelib::runtime::collector::Collect<OrderItemResult>,
        error: &impl servicelib::runtime::collector::Collect<InventoryFailure>,
    ) {
        let (available, reserved) = reserve(self.stock.get(&value.sku), value.quantity);
        if reserved {
            let result = OrderItemResult {
                order_id: value.order_id.clone(),
                item_id: value.item_id.clone(),
                sku: value.sku.clone(),
                requested_qty: value.quantity,
                available_qty: available,
                reserved: true,
                status: "CONFIRMED".to_owned(),
                unit_price: value.unit_price,
                error: String::new(),
            };
            out.collect(context, result).await;
        } else {
            error
                .collect(
                    context,
                    InventoryFailure {
                        item: value.clone(),
                        available_qty: available,
                    },
                )
                .await;
        }
    }
}

fn reserve(stock: Option<&AtomicI32>, quantity: i32) -> (i32, bool) {
    let Some(stock) = stock else {
        return (0, false);
    };
    let mut available = stock.load(Ordering::Relaxed);
    while available >= quantity {
        match stock.compare_exchange_weak(
            available,
            available - quantity,
            Ordering::Relaxed,
            Ordering::Relaxed,
        ) {
            Ok(_) => return (quantity, true),
            Err(actual) => available = actual,
        }
    }
    (available, false)
}

#[derive(Default)]
pub struct GetInventoryItemDataDependencies {}

pub async fn make_get_inventory_item_data(
    _context: MessageContext,
    _config: servicelib::runtime::config::ProcessStreamConfig,
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<GetInventoryItemDataDependencies>,
) -> RuntimeResult<GetInventoryItemData> {
    Ok(GetInventoryItemData::default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal::functions::test_support::*;

    #[tokio::test]
    async fn process_preserves_identity_price_and_remaining_stock() {
        let function = GetInventoryItemData::default();
        let output = Recording::<OrderItemResult>::default();
        let error = Recording::<InventoryFailure>::default();
        let item = OrderItem {
            order_id: "order-1".into(),
            item_id: "item-1".into(),
            sku: "SKU-003".into(),
            quantity: 20,
            unit_price: 12.5,
        };
        let stream = stream();
        function
            .process(context(), &stream, &item, &output, &error)
            .await;
        let results = output.take();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].order_id, item.order_id);
        assert_eq!(results[0].item_id, item.item_id);
        assert_eq!(results[0].sku, item.sku);
        assert_eq!(results[0].requested_qty, 20);
        assert_eq!(results[0].unit_price, item.unit_price);
        assert_eq!(results[0].available_qty, 20);
        assert!(results[0].reserved);
        assert_eq!(results[0].status, "CONFIRMED");
        assert!(error.take().is_empty());
        function
            .process(context(), &stream, &item, &output, &error)
            .await;
        assert!(output.take().is_empty());
        let failures = error.take();
        assert_eq!(failures.len(), 1);
        assert_eq!(failures[0].item.item_id, item.item_id);
        assert_eq!(failures[0].item.unit_price, item.unit_price);
        assert_eq!(failures[0].available_qty, 5);
    }

    #[test]
    fn rejected_reservation_preserves_stock() {
        let stock = AtomicI32::new(2);
        assert_eq!(reserve(Some(&stock), 3), (2, false));
        assert_eq!(stock.load(Ordering::Relaxed), 2);
        assert_eq!(reserve(Some(&stock), 2), (2, true));
        assert_eq!(stock.load(Ordering::Relaxed), 0);
        assert_eq!(reserve(None, 1), (0, false));
    }

    #[test]
    fn reservation_is_atomic_and_never_overdraws() {
        let stock = AtomicI32::new(100);
        std::thread::scope(|scope| {
            for _ in 0..200 {
                scope.spawn(|| {
                    reserve(Some(&stock), 1);
                });
            }
        });
        assert_eq!(stock.load(Ordering::Relaxed), 0);
    }

    #[tokio::test]
    async fn starts_with_the_documented_stock() {
        let function = GetInventoryItemData::default();
        for (sku, stock) in [
            ("SKU-001", 100),
            ("SKU-002", 50),
            ("SKU-003", 25),
            ("UNKNOWN", 0),
        ] {
            let output = Recording::<OrderItemResult>::default();
            let error = Recording::<InventoryFailure>::default();
            let item = OrderItem {
                sku: sku.into(),
                quantity: stock + 1,
                ..Default::default()
            };
            function
                .process(context(), &stream(), &item, &output, &error)
                .await;
            assert!(output.take().is_empty());
            assert_eq!(error.take()[0].available_qty, stock, "{sku}");
        }
    }
}
