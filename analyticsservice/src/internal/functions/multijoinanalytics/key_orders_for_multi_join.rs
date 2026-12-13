use servicelib::{
    MessageContext,
    operators::KeyByFunction,
    runtime::{
        common::Stream,
        datastruct::KeyValue,
        environment::{ServiceEnvironment, RuntimeResult},
    },
};

use crate::internal::types::AnalyticsEvent;

#[derive(Clone, Default)]
pub struct KeyOrdersForMultiJoin;
impl KeyByFunction<AnalyticsEvent, String, AnalyticsEvent> for KeyOrdersForMultiJoin {
    async fn key_by(
        &self,
        context: MessageContext,
        _stream: &dyn Stream,
        value: &AnalyticsEvent,
        out: &impl servicelib::runtime::collector::Collect<KeyValue<String, AnalyticsEvent>>,
    ) {
        out.collect(
            context,
            KeyValue {
                key: value.key.clone(),
                value: value.clone(),
            },
        )
        .await;
    }
}
#[derive(Default)]
pub struct KeyOrdersForMultiJoinDependencies {}

pub async fn make_key_orders_for_multi_join(
    _context: MessageContext,
    _config: servicelib::runtime::config::KeyByStreamConfig,
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<KeyOrdersForMultiJoinDependencies>,
) -> RuntimeResult<KeyOrdersForMultiJoin> {
    Ok(KeyOrdersForMultiJoin)
}
