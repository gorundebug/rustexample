use std::time::Duration;

use servicelib::{
    MessageContext,
    operators::DelayFunction,
    runtime::{
        common::RuntimeStream,
        environment::{RuntimeEnvironment, RuntimeResult},
    },
};

use crate::internal::types::Order;

#[derive(Default)]
pub struct SoftDeadline;

impl DelayFunction<Order> for SoftDeadline {
    async fn duration(
        &self,
        context: MessageContext,
        stream: &dyn RuntimeStream,
        _value: &Order,
    ) -> Duration {
        let margin = stream
            .environment()
            .stream_config(stream.id())
            .and_then(|config| config.delay().map(|delay| delay.duration))
            .unwrap_or_default();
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
    _environment: RuntimeEnvironment,
    _dependencies: Option<SoftDeadlineDependencies>,
) -> RuntimeResult<SoftDeadline> {
    Ok(SoftDeadline)
}
