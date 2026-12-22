use crate::pr_url::{PrRef, valid_name};
use serde::Deserialize;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Mode {
    #[default]
    Grok,
    Codex,
    Auto,
}

impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Self::Grok => "grok",
            Self::Codex => "codex",
            Self::Auto => "auto",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Policy {
    pub mode: Mode,
    pub default: Mode,
    pub codex_model: Option<String>,
    pub codex_repositories: Vec<String>,
    pub own_repositories: Vec<String>,
}

impl Policy {
    pub(super) fn validate(&self) -> Result<(), &'static str> {
        if self.default == Mode::Auto {
            return Err("default must be grok or codex");
        }
        for (list, message) in [
            (
                &self.codex_repositories,
                "codex_repositories requires exact owner/repo entries",
            ),
            (
                &self.own_repositories,
                "own_repositories requires exact owner/repo entries",
            ),
        ] {
            if list.iter().any(|entry| {
                !entry
                    .split_once('/')
                    .is_some_and(|(owner, repo)| valid_name(owner) && valid_name(repo))
            }) {
                return Err(message);
            }
        }
        if let Some(model) = &self.codex_model {
            if !valid_name(model) {
                return Err("codex_model must be a model ID");
            }
        } else if !self.codex_repositories.is_empty() {
            return Err("set codex_model before enabling repositories");
        }
        if (self.mode == Mode::Codex || self.default == Mode::Codex)
            && self.codex_repositories.is_empty()
        {
            return Err("set codex_model and codex_repositories before selecting Codex");
        }
        Ok(())
    }

    pub fn tracks_own(&self, pr: &PrRef) -> bool {
        let slug = format!("{}/{}", pr.owner, pr.repo);
        self.own_repositories
            .iter()
            .any(|r| r.eq_ignore_ascii_case(&slug))
    }

    pub fn model_for(&self, pr: &PrRef) -> Option<&str> {
        let slug = format!("{}/{}", pr.owner, pr.repo);
        self.codex_repositories
            .iter()
            .any(|repo| repo.eq_ignore_ascii_case(&slug))
            .then_some(self.codex_model.as_deref())
            .flatten()
    }
}
