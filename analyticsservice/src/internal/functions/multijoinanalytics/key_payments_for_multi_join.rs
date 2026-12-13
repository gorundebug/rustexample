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
pub struct KeyPaymentsForMultiJoin;
impl KeyByFunction<AnalyticsEvent, String, AnalyticsEvent> for KeyPaymentsForMultiJoin {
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
pub struct KeyPaymentsForMultiJoinDependencies {}

pub async fn make_key_payments_for_multi_join(
    _context: MessageContext,
    _config: servicelib::runtime::config::KeyByStreamConfig,
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<KeyPaymentsForMultiJoinDependencies>,
) -> RuntimeResult<KeyPaymentsForMultiJoin> {
    Ok(KeyPaymentsForMultiJoin)
}
