#![allow(dead_code)]

use std::sync::{Arc, Mutex};

use servicelib::{
    MessageContext, Payload,
    operators::InputStream,
    runtime::{
        collector::Collect,
        common::Consumer,
        config::{InputStreamConfig, StreamConfig},
        datasource::StreamContext,
        environment::RuntimeEnvironment,
        stream::Stream,
    },
};

pub struct Recording<T>(Mutex<Vec<T>>);
impl<T> Default for Recording<T> {
    fn default() -> Self {
        Self(Mutex::new(Vec::new()))
    }
}
impl<T> Recording<T> {
    pub fn take(&self) -> Vec<T> {
        std::mem::take(&mut *self.0.lock().unwrap())
    }
}
impl<T: Clone + Send + Sync + 'static> Collect<T> for Recording<T> {
    async fn out(&self, context: MessageContext, value: T) {
        assert_eq!(context.stream_id(), Some("request-1"));
        self.0.lock().unwrap().push(value);
    }
    async fn out_payload(&self, context: MessageContext, value: Payload<T>) {
        self.out(context, value.into_value()).await;
    }
}
impl<T: Clone + Send + Sync + 'static> Consumer<T> for Recording<T> {
    async fn consume(&self, context: MessageContext, value: Payload<T>) {
        self.out_payload(context, value).await;
    }
}
pub fn context() -> MessageContext {
    MessageContext::default().with_stream_id("request-1")
}
pub fn stream() -> Stream<String> {
    Stream::new(&StreamConfig::new(1, "test"), RuntimeEnvironment::default())
}
#[allow(dead_code)]
pub fn input<
    T: Clone + Send + Sync + 'static,
    R: Send + Sync + 'static,
    E: Send + Sync + 'static,
>(
    out: Arc<Recording<T>>,
) -> StreamContext<T, R, E> {
    let input = InputStream::new(
        &InputStreamConfig {
            stream: StreamConfig::new(1, "input"),
            endpoint_id: 1,
        },
        RuntimeEnvironment::default(),
    );
    input.stream().set_consumer(out, 2);
    StreamContext::new(input)
}

/// Keeps the errors that the tested code reports through `tracing`.
#[derive(Clone, Default)]
pub struct RecordedErrors(Arc<Mutex<Vec<String>>>);

impl RecordedErrors {
    pub fn take(&self) -> Vec<String> {
        std::mem::take(&mut *self.0.lock().unwrap())
    }
}

impl tracing::field::Visit for RecordedErrors {
    fn record_error(
        &mut self,
        _field: &tracing::field::Field,
        value: &(dyn std::error::Error + 'static),
    ) {
        self.0.lock().unwrap().push(value.to_string());
    }

    fn record_debug(&mut self, _field: &tracing::field::Field, _value: &dyn std::fmt::Debug) {}
}

impl tracing::Subscriber for RecordedErrors {
    fn enabled(&self, metadata: &tracing::Metadata<'_>) -> bool {
        *metadata.level() == tracing::Level::ERROR
    }

    fn new_span(&self, _span: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        tracing::span::Id::from_u64(1)
    }

    fn record(&self, _span: &tracing::span::Id, _values: &tracing::span::Record<'_>) {}

    fn record_follows_from(&self, _span: &tracing::span::Id, _follows: &tracing::span::Id) {}

    fn event(&self, event: &tracing::Event<'_>) {
        event.record(&mut self.clone());
    }

    fn enter(&self, _span: &tracing::span::Id) {}

    fn exit(&self, _span: &tracing::span::Id) {}
}
