mod contract;

use super::envelope::classify_for;
use super::schema::Schemas;
use super::{Agent, AgentOutcome, AgentRequest, FailureKind, gitwrap, spawn};
use crate::config::GrokOutput;
use crate::error::Error;
use crate::procenv::{InheritedEnv, Pairs};
use crate::store::records::Metrics;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub(crate) use contract::{AUTH_ENV, LOCKED_ENV};
#[cfg(test)]
pub(crate) use contract::{TestOverrides, user_prompt};

#[cfg(test)]
mod cancel_tests;
#[cfg(test)]
mod contract_tests;
#[cfg(test)]
mod env_tests;
#[cfg(test)]
mod live_cursor;
#[cfg(test)]
mod tests;

pub(crate) struct ClaudeCli {
    env: Pairs,
    pub(super) real_git: PathBuf,
    pub(super) schemas: Schemas,
    pub(super) output: GrokOutput,
    #[cfg(test)]
    overrides: TestOverrides,
}

impl ClaudeCli {
    pub fn new(env: &InheritedEnv) -> Result<ClaudeCli, Error> {
        let path = env.get("PATH").unwrap_or_default();
        let real_git = gitwrap::find_git(path).ok_or(Error::NoGit)?;
        let mut vars = env.pick(&AUTH_ENV);
        vars.push(("GIT_CONFIG_GLOBAL".into(), "/dev/null".into()));
        vars.push(("GIT_CONFIG_NOSYSTEM".into(), "1".into()));
        for (name, value) in LOCKED_ENV {
            vars.push(((*name).into(), (*value).into()));
        }
        Ok(ClaudeCli {
            env: vars,
            real_git,
            schemas: Schemas::load()?,
            output: GrokOutput::default(),
            #[cfg(test)]
            overrides: TestOverrides::default(),
        })
    }

    pub fn with_output(mut self, output: GrokOutput) -> Self {
        self.output = output;
        self
    }

    pub fn env_vars(&self) -> &[(OsString, OsString)] {
        &self.env
    }

    pub fn args_for(&self, request: &AgentRequest, rules: &str) -> Vec<OsString> {
        contract::adjust(
            self,
            contract::production_args(request, &self.schemas.cli_arg, rules, self.output),
        )
    }

    pub(super) fn run_env(&self, bin: &Path) -> Result<Pairs, Error> {
        let current = self.env_vars().iter().find(|(name, _)| name == "PATH");
        let current = current.map_or_default(|(_, value)| value.as_os_str());
        let dirs = std::iter::once(bin.to_path_buf()).chain(std::env::split_paths(current));
        let path = std::env::join_paths(dirs).map_err(std::io::Error::other);
        let path = path.map_err(Error::io("build the agent PATH"))?;
        let mut env: Pairs = self
            .env
            .iter()
            .filter(|(name, _)| name != "PATH")
            .cloned()
            .collect();
        env.push(("PATH".into(), path));
        Ok(env)
    }

    #[cfg(test)]
    pub fn with_overrides(mut self, overrides: TestOverrides) -> ClaudeCli {
        for (name, value) in &overrides.extra_env {
            self.env.retain(|(have, _)| have != name);
            self.env.push((name.clone(), value.clone()));
        }
        self.overrides = overrides;
        self
    }
}

impl Agent for ClaudeCli {
    async fn run(&self, request: &AgentRequest) -> AgentOutcome {
        match Box::pin(spawn::invoke(self, request)).await {
            Ok(Some(captured)) => classify_for(&captured, &self.schemas, self.output),
            Ok(None) => AgentOutcome::Cancelled {
                metrics: Metrics::default(),
            },
            Err(detail) => AgentOutcome::Failed {
                kind: FailureKind::CliError,
                detail: *detail,
                metrics: Metrics::default(),
            },
        }
    }
}
