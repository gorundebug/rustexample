use std::time::Duration;

use servicelib::{
    MessageContext,
    operators::DelayFunction,
    runtime::{
        collector::Collect,
        common::Stream,
        environment::{RuntimeError, RuntimeResult, ServiceEnvironment},
    },
};

use crate::internal::types::Order;

/// Trigger the timeout branch shortly before the request deadline, leaving the configured
/// duration to assemble a response.
/// When no request deadline exists, use the configured duration itself. Never wait past an
/// existing deadline.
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

    async fn delay_error(
        &self,
        _context: MessageContext,
        _stream: &dyn Stream,
        _value: &Order,
        error: RuntimeError,
        _out: &impl Collect<Order>,
    ) {
        // The value is dropped: its delay did not complete.
        tracing::error!(
            error = &error as &(dyn std::error::Error + 'static),
            "soft deadline failed"
        );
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

    #[tokio::test]
    async fn logs_a_failed_delay_and_emits_nothing() {
        let out = Recording::default();
        let errors = RecordedErrors::default();
        let _subscriber = tracing::subscriber::set_default(errors.clone());
        let order = Order {
            id: "order-1".into(),
            customer_id: String::new(),
            items: vec![],
            total_amount: 0.0,
            created_at: chrono::Utc::now(),
            trace_id: String::new(),
        };
        let failure = RuntimeError::InvalidConfiguration("timer failed".into());
        let expected = failure.to_string();
        SoftDeadline::default()
            .delay_error(context(), &stream(), &order, failure, &out)
            .await;
        assert!(out.take().is_empty());
        assert_eq!(errors.take(), [expected]);
    }

    #[tokio::test]
    async fn leaves_the_margin_before_the_deadline_and_follows_configuration_reloads() {
        use servicelib::runtime::{
            config::{CallSemantics, DelayStreamConfig, RuntimeConfig, StreamConfig},
            environment::RuntimeEnvironment,
        };
        let config = |millis| DelayStreamConfig {
            stream: StreamConfig::new(7, "soft deadline"),
            duration: Duration::from_millis(millis),
        };
        let environment = RuntimeEnvironment::default();
        let function = make_soft_deadline(
            context(),
            config(10_000),
            std::sync::Arc::new(environment.clone()),
            None,
        )
        .await
        .unwrap();
        let order = Order {
            id: "order-1".into(),
            customer_id: String::new(),
            items: vec![],
            total_amount: 0.0,
            created_at: chrono::Utc::now(),
            trace_id: String::new(),
        };
        let deadline = tokio::time::Instant::now() + Duration::from_secs(60);
        let delay = function
            .duration(MessageContext::with_deadline(deadline), &stream(), &order)
            .await;
        assert!(delay > Duration::from_secs(40) && delay <= Duration::from_secs(50));

        let publish = |streams: Vec<DelayStreamConfig>| {
            environment.publish_runtime_config(std::sync::Arc::new(
                RuntimeConfig::from_parts(
                    CallSemantics::FunctionCall,
                    [],
                    streams.into_iter().map(Into::into),
                    [],
                    [],
                    [],
                    [],
                )
                .unwrap(),
            ))
        };
        publish(vec![config(400)]).unwrap();
        let updated = function.duration(context(), &stream(), &order).await;
        assert_eq!(updated, Duration::from_millis(400));
        assert!(publish(vec![]).is_err());
        let kept = function.duration(context(), &stream(), &order).await;
        assert_eq!(kept, Duration::from_millis(400));
    }
}
