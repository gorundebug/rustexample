use std::sync::{Arc, Mutex};

use servicelib::{
    CallableSubStream, MessageContext, Payload, SubStreamCollectorFunc,
    operators::MapFunction,
    runtime::{
        common::Stream,
        environment::{RuntimeResult, ServiceEnvironment},
    },
};

use crate::internal::types::{AnalyticsEvent, AnalyticsResult};

/// Invoke the service-local analytics SubStream and emit its returned result.
#[derive(Clone)]
pub struct InvokeAnalyticsSubstream {
    substream: Arc<dyn CallableSubStream<AnalyticsEvent, AnalyticsResult>>,
}

impl InvokeAnalyticsSubstream {
    pub fn new(substream: Arc<dyn CallableSubStream<AnalyticsEvent, AnalyticsResult>>) -> Self {
        Self { substream }
    }
}

impl MapFunction<AnalyticsEvent, AnalyticsResult> for InvokeAnalyticsSubstream {
    async fn map(
        &self,
        context: MessageContext,
        _stream: &dyn Stream,
        value: &AnalyticsEvent,
        out: &impl servicelib::runtime::collector::Collect<AnalyticsResult>,
    ) {
        let results = Arc::new(Mutex::new(Vec::<(MessageContext, AnalyticsResult)>::new()));
        let collected = Arc::clone(&results);
        self.substream
            .consume(
                context,
                value.clone(),
                Arc::new(SubStreamCollectorFunc(
                    move |result_context: MessageContext, result: Payload<AnalyticsResult>| {
                        let collected = Arc::clone(&collected);
                        async move {
                            collected
                                .lock()
                                .expect("analytics SubStream result lock poisoned")
                                .push((result_context, result.into_value()));
                            true
                        }
                    },
                )),
            )
            .await
            .expect("analytics SubStream invocation failed");
        let results = std::mem::take(
            &mut *results
                .lock()
                .expect("analytics SubStream result lock poisoned"),
        );
        for (result_context, result) in results {
            out.collect(result_context, result).await;
        }
    }
}

pub struct InvokeAnalyticsSubstreamDependencies {
    pub analyze_analytics_substream: Arc<dyn CallableSubStream<AnalyticsEvent, AnalyticsResult>>,
}

pub async fn make_invoke_analytics_substream(
    _context: MessageContext,
    _config: servicelib::runtime::config::MapStreamConfig,
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    dependencies: Option<InvokeAnalyticsSubstreamDependencies>,
) -> RuntimeResult<InvokeAnalyticsSubstream> {
    let dependencies = dependencies.ok_or_else(|| {
        servicelib::runtime::environment::RuntimeError::InvalidConfiguration(
            "InvokeAnalyticsSubstream requires the generated SubStream handle".into(),
        )
    })?;
    Ok(InvokeAnalyticsSubstream::new(
        dependencies.analyze_analytics_substream,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal::functions::test_support::*;

    use async_trait::async_trait;
    use servicelib::{
        SubStreamCollector,
        runtime::{
            config::{MapStreamConfig, StreamConfig},
            environment::RuntimeEnvironment,
        },
    };

    struct Substream;
    #[async_trait]
    impl CallableSubStream<AnalyticsEvent, AnalyticsResult> for Substream {
        async fn consume(
            &self,
            context: MessageContext,
            value: AnalyticsEvent,
            out: Arc<dyn SubStreamCollector<AnalyticsResult>>,
        ) -> RuntimeResult<()> {
            assert_eq!(context.stream_id(), Some("request-1"));
            assert_eq!((&value.key[..], value.value), ("substream", 7));
            assert!(
                out.out(
                    context,
                    Payload::new(AnalyticsResult {
                        key: value.key,
                        total: 14,
                        kind: "substream".into()
                    })
                )
                .await
            );
            Ok(())
        }
    }

    #[tokio::test]
    async fn maker_requires_substream_and_returns_its_result() {
        let config = MapStreamConfig {
            stream: StreamConfig::new(1, "test"),
        };
        let environment = Arc::new(RuntimeEnvironment::default());
        assert!(
            make_invoke_analytics_substream(context(), config.clone(), environment.clone(), None)
                .await
                .is_err()
        );
        let function = make_invoke_analytics_substream(
            context(),
            config,
            environment,
            Some(InvokeAnalyticsSubstreamDependencies {
                analyze_analytics_substream: Arc::new(Substream),
            }),
        )
        .await
        .unwrap();
        let out = Recording::default();
        let value = AnalyticsEvent {
            key: "substream".into(),
            value: 7,
            kind: "input".into(),
        };
        function.map(context(), &stream(), &value, &out).await;
        let results = out.take();
        assert_eq!(results.len(), 1);
        assert_eq!(
            (&results[0].key[..], results[0].total, &results[0].kind[..]),
            ("substream", 14, "substream")
        );
    }

    struct FailingSubstream;
    #[async_trait]
    impl CallableSubStream<AnalyticsEvent, AnalyticsResult> for FailingSubstream {
        async fn consume(
            &self,
            _context: MessageContext,
            _value: AnalyticsEvent,
            _out: Arc<dyn SubStreamCollector<AnalyticsResult>>,
        ) -> RuntimeResult<()> {
            Err(
                servicelib::runtime::environment::RuntimeError::InvalidConfiguration(
                    "substream unavailable".into(),
                ),
            )
        }
    }

    #[tokio::test]
    #[should_panic(expected = "substream unavailable")]
    async fn substream_failure_is_not_lost() {
        let value = AnalyticsEvent {
            key: "substream".into(),
            value: 7,
            kind: "input".into(),
        };
        InvokeAnalyticsSubstream::new(Arc::new(FailingSubstream))
            .map(context(), &stream(), &value, &Recording::default())
            .await;
    }
}
