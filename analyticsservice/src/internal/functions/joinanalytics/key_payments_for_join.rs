use servicelib::{
    MessageContext,
    operators::KeyByFunction,
    runtime::{
        common::Stream,
        datastruct::KeyValue,
        environment::{RuntimeResult, ServiceEnvironment},
    },
};

use crate::internal::types::AnalyticsEvent;

/// Key the payment analytics event by correlation key.
#[derive(Clone, Default)]
pub struct KeyPaymentsForJoin;

impl KeyByFunction<AnalyticsEvent, String, AnalyticsEvent> for KeyPaymentsForJoin {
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
pub struct KeyPaymentsForJoinDependencies {}

pub async fn make_key_payments_for_join(
    _context: MessageContext,
    _config: servicelib::runtime::config::KeyByStreamConfig,
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<KeyPaymentsForJoinDependencies>,
) -> RuntimeResult<KeyPaymentsForJoin> {
    Ok(KeyPaymentsForJoin)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal::functions::test_support::*;

    #[tokio::test]
    async fn preserves_key_and_input_value() {
        let input = AnalyticsEvent {
            key: "order-1".into(),
            value: 12,
            kind: "event".into(),
        };
        let out = Recording::default();
        KeyPaymentsForJoin
            .key_by(context(), &stream(), &input, &out)
            .await;
        let results = out.take();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].key, input.key);
        assert_eq!(results[0].value.key, input.key);
        assert_eq!(results[0].value.value, input.value);
        assert_eq!(results[0].value.kind, input.kind);
    }
}
