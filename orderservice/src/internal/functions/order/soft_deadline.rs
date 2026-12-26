use std::time::Duration;

use servicelib::{
    MessageContext,
    operators::DelayFunction,
    runtime::{
        common::Stream,
        environment::{RuntimeResult, ServiceEnvironment},
    },
};

use crate::internal::types::Order;

#[derive(Default)]
pub struct SoftDeadline {
    margin: std::sync::Arc<std::sync::atomic::AtomicU64>,
}

impl DelayFunction<Order> for SoftDeadline {
    async fn duration(
        &self,
        context: MessageContext,
        _stream: &dyn Stream,
        _value: &Order,
    ) -> Duration {
        let margin = Duration::from_millis(self.margin.load(std::sync::atomic::Ordering::Relaxed));
        context.deadline().map_or(margin, |deadline| {
            deadline
                .saturating_duration_since(tokio::time::Instant::now())
                .saturating_sub(margin)
        })
    }
}

#[derive(Default)]
pub struct SoftDeadlineDependencies {}

pub async fn make_soft_deadline(
    _context: MessageContext,
    _config: servicelib::runtime::config::DelayStreamConfig,
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<SoftDeadlineDependencies>,
) -> RuntimeResult<SoftDeadline> {
    let margin = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(
        _config.duration.as_millis() as u64,
    ));
    let update = margin.clone();
    let id = _config.stream.id;
    let parse = move |snapshot: &servicelib::runtime::config::RuntimeConfig| {
        snapshot
            .stream_by_id(id)
            .and_then(|cfg| cfg.delay().map(|delay| delay.duration))
            .ok_or_else(|| {
                servicelib::runtime::environment::RuntimeError::InvalidConfiguration(
                    "delay stream missing or changed type".into(),
                )
            })
    };
    _environment.register_config_listener(std::sync::Arc::new(
        servicelib::runtime::environment::ConfigListenerFunctions {
            verify: move |snapshot: &servicelib::runtime::config::RuntimeConfig| {
                parse(snapshot).map(|_| ())
            },
            apply: move |snapshot: &servicelib::runtime::config::RuntimeConfig| {
                let duration =
                    parse(snapshot).expect("ApplyConfig: verified config failed parsing");
                update.store(
                    duration.as_millis() as u64,
                    std::sync::atomic::Ordering::Relaxed,
                );
            },
        },
    ));
    Ok(SoftDeadline { margin })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal::functions::test_support::*;

    #[tokio::test]
    async fn uses_configured_margin_and_never_waits_past_deadline() {
        let function = SoftDeadline {
            margin: std::sync::Arc::new(std::sync::atomic::AtomicU64::new(250)),
        };
        let order = Order {
            id: "order-1".into(),
            customer_id: String::new(),
            items: vec![],
            total_amount: 0.0,
            created_at: chrono::Utc::now(),
            trace_id: String::new(),
        };
        assert_eq!(
            function.duration(context(), &stream(), &order).await,
            Duration::from_millis(250)
        );
        let expired = MessageContext::with_deadline(tokio::time::Instant::now());
        assert_eq!(
            function.duration(expired, &stream(), &order).await,
            Duration::ZERO
        );
    }
}
