use servicelib::{
    MessageContext,
    runtime::{
        config::ConfigLoader,
        environment::{RuntimeEnvironment, RuntimeResult},
    },
};

use super::service_generated::{GeneratedService, ServiceFunctions, ServiceMakers};
use crate::internal::config::Config;
use crate::internal::functions::{
    InvokeAnalyticsSubstreamDependencies, make_invoke_analytics_substream,
};

/// User-owned service extension surface. Generated graph and transport wiring
/// live in `service.generated.rs`, so graph changes never add concrete entity
/// names to this file.
pub struct Service {
    generated: GeneratedService,
}
impl std::ops::Deref for Service {
    type Target = GeneratedService;
    fn deref(&self) -> &Self::Target {
        &self.generated
    }
}

impl Service {
    fn custom_makers_init(
        _context: MessageContext,
        makers: &mut ServiceMakers,
    ) -> RuntimeResult<()> {
        let substream = makers
            .substreams
            .get_analyze_analytics_substream_substream();
        makers.invoke_analytics_substream =
            std::sync::Arc::new(move |context, config, environment| {
                let dependencies = InvokeAnalyticsSubstreamDependencies {
                    analyze_analytics_substream: substream.clone(),
                };
                Box::pin(make_invoke_analytics_substream(
                    context,
                    config,
                    environment,
                    Some(dependencies),
                ))
            });
        Ok(())
    }

    fn custom_functions_init(
        _context: MessageContext,
        functions: &mut ServiceFunctions,
    ) -> RuntimeResult<()> {
        // Configure constructed functions before the graph is wired.
        let _ = functions;
        Ok(())
    }

    pub async fn new(
        context: MessageContext,
        config: &Config,
        environment: RuntimeEnvironment,
        config_loader: ConfigLoader<Config>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            generated: GeneratedService::new(
                context,
                config,
                environment,
                config_loader,
                Self::custom_makers_init,
                Self::custom_functions_init,
            )
            .await?,
        })
    }

    pub async fn run(self, context: MessageContext) -> Result<(), Box<dyn std::error::Error>> {
        self.generated.run(context).await
    }
}
