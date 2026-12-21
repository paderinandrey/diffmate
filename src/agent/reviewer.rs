use super::claude::ClaudeCli;
use super::{Agent, AgentOutcome, AgentRequest, codex};
use crate::app::AppConfig;
use crate::error::Error;
use crate::procenv::Pairs;

pub(crate) struct ReviewCli {
    grok: ClaudeCli,
    codex_env: Pairs,
}

impl ReviewCli {
    pub fn new(config: &AppConfig) -> Result<Self, Error> {
        Ok(Self {
            grok: ClaudeCli::new(&config.env)?.with_output(config.settings.grok_output),
            codex_env: codex::environment(config),
        })
    }
}

impl Agent for ReviewCli {
    async fn run(&self, request: &AgentRequest) -> AgentOutcome {
        match &request.codex_model {
            Some(model) => {
                Box::pin(codex::run(
                    request,
                    &self.codex_env,
                    model,
                    &self.grok.schemas,
                ))
                .await
            }
            None => self.grok.run(request).await,
        }
    }
}
