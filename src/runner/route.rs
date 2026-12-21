use crate::config::review::{Mode, Policy};
use crate::error::Error;
use crate::git::{Author, Git};
use crate::pr_url::PrRef;
use crate::store::{JobId, Store, records::Revision};
use std::path::Path;

#[derive(Debug)]
pub(crate) struct Choice {
    pub codex_model: Option<String>,
    pub reason: &'static str,
}

impl Choice {
    pub fn provider(&self) -> &'static str {
        self.codex_model.as_ref().map_or("grok", |_| "codex")
    }

    pub fn model(&self) -> &str {
        self.codex_model.as_deref().unwrap_or("cli-default")
    }
}

pub(super) async fn select<G: Git>(
    policy: &Policy,
    pr: &PrRef,
    repo: &Path,
    git: &G,
    revision: &Revision,
    (store, job): (&Store, JobId),
    requested: Option<&str>,
) -> Result<Choice, Error> {
    let model = policy.model_for(pr);
    let head = revision.head_sha.clone();
    let previous = store.previous_reviewer(job, head).await?;
    if let Some((reviewer, pinned)) = previous {
        let codex_model = match reviewer.as_str() {
            "grok" => None,
            "codex" if model == Some(&pinned) => Some(pinned),
            _ => return Err(Error::Reviewer("previous reviewer is no longer permitted")),
        };
        return Ok(Choice {
            codex_model,
            reason: "retry",
        });
    }
    let mode = match requested {
        Some(name) => <Mode as clap::ValueEnum>::from_str(name, false)
            .map_err(|_| Error::Reviewer("invalid reviewer override"))?,
        None => policy.mode,
    };
    let author = if mode == Mode::Auto && model.is_some() {
        git.attribution(repo, &revision.merge_base_sha, &revision.head_sha)
            .await
    } else {
        None
    };
    decide(mode, policy.default, requested.is_some(), model, author)
}

fn decide(
    mode: Mode,
    default: Mode,
    manual: bool,
    model: Option<&str>,
    author: Option<Author>,
) -> Result<Choice, Error> {
    let (reviewer, reason) = match mode {
        Mode::Auto if model.is_none() => {
            (Mode::Grok, "auto: Codex not enabled for this repository")
        }
        Mode::Auto => match author {
            Some(Author::Claude) => (Mode::Codex, "auto: Claude co-author"),
            Some(Author::Codex) => (Mode::Grok, "auto: Codex co-author"),
            None => (default, "auto: default"),
        },
        _ if manual => (mode, "manual"),
        _ => (mode, "configured"),
    };
    let codex_model = if reviewer == Mode::Codex {
        Some(
            model
                .ok_or(Error::Reviewer(
                    "Codex requires an allowed repository and a configured model",
                ))?
                .to_owned(),
        )
    } else {
        None
    };
    Ok(Choice {
        codex_model,
        reason,
    })
}

#[cfg(test)]
mod tests;
