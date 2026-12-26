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
