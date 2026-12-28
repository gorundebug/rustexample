use chrono::Utc;

use servicelib::{
    MessageContext,
    operators::MapFunction,
    runtime::{
        common::Stream,
        environment::{RuntimeResult, ServiceEnvironment},
    },
};

use crate::internal::types::{Order, OrderState};

/// Produce a TIMED_OUT order result that preserves the order ID and submitted total.
/// Do not add item results at this stage; results received before the timeout are included in the
/// final response.
/// Record the time when this result is produced.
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal::functions::test_support::*;

    #[tokio::test]
    async fn timeout_preserves_order_identity_and_total() {
        let order = Order {
            id: "order-1".into(),
            customer_id: String::new(),
            items: vec![],
            total_amount: 24.0,
            created_at: Utc::now(),
            trace_id: String::new(),
        };
        let out = Recording::default();
        MapToOrderState
            .map(context(), &stream(), &order, &out)
            .await;
        let results = out.take();
        assert_eq!(results.len(), 1);
        assert_eq!(
            (&results[0].order_id[..], &results[0].status[..]),
            ("order-1", "TIMED_OUT")
        );
        assert_eq!(results[0].total_amount, 24.0);
        assert!(results[0].confirmed_items.is_empty());
        assert!((Utc::now() - results[0].processed_at).num_seconds() < 60);
    }
}
