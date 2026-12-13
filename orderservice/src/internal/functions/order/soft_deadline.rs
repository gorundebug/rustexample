use std::time::Duration;

use servicelib::{
    MessageContext,
    operators::DelayFunction,
    runtime::{
        common::Stream,
        environment::{ServiceEnvironment, RuntimeResult},
    },
};

use crate::internal::types::Order;

#[derive(Default)]
pub struct SoftDeadline { margin: std::sync::Arc<std::sync::atomic::AtomicU64> }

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
    let margin = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(_config.duration.as_millis() as u64));
    let update = margin.clone();
    let id = _config.stream.id;
    _environment.register_config_listener(std::sync::Arc::new(move |snapshot| {
        if let Some(duration) = snapshot.stream_by_id(id).and_then(|cfg| cfg.delay().map(|delay| delay.duration)) {
            update.store(duration.as_millis() as u64, std::sync::atomic::Ordering::Relaxed);
        }
    }));
    Ok(SoftDeadline { margin })
}
