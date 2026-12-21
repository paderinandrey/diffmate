use super::GhCli;
use crate::{error::Error, proc::run_tool_with_stdin};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Clone, Default, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct Access {
    pub viewer_can_reply: bool,
    pub viewer_can_resolve: bool,
    pub viewer_can_unresolve: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) enum Action {
    Reply(String),
    Resolve,
    Reopen,
}

impl Action {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Reply(_) => "Reply",
            Self::Resolve => "Resolve",
            Self::Reopen => "Reopen",
        }
    }

    pub fn allowed(&self, resolved: bool, access: &Access) -> bool {
        match self {
            Self::Reply(text) => access.viewer_can_reply && !text.trim().is_empty(),
            Self::Resolve => !resolved && access.viewer_can_resolve,
            Self::Reopen => resolved && access.viewer_can_unresolve,
        }
    }

    fn payload(&self, id: &str) -> Value {
        let (kind, mutation, selection, input) = match self {
            Self::Reply(body) => (
                "AddPullRequestReviewThreadReply",
                "addPullRequestReviewThreadReply",
                "comment{id}",
                json!({"pullRequestReviewThreadId":id,"body":body}),
            ),
            Self::Resolve => (
                "ResolveReviewThread",
                "resolveReviewThread",
                "thread{id isResolved}",
                json!({"threadId":id}),
            ),
            Self::Reopen => (
                "UnresolveReviewThread",
                "unresolveReviewThread",
                "thread{id isResolved}",
                json!({"threadId":id}),
            ),
        };
        let query = format!(
            "mutation($input:{kind}Input!){{change:{mutation}(input:$input){{{selection}}}}}"
        );
        json!({"query":query,"variables":{"input":input}})
    }

    fn acknowledged(&self, id: &str, data: &Value) -> bool {
        if data
            .get("errors")
            .is_some_and(|v| !v.as_array().is_some_and(Vec::is_empty))
        {
            return false;
        }
        let change = &data["data"]["change"];
        match self {
            Self::Reply(_) => change["comment"]["id"]
                .as_str()
                .is_some_and(|v| !v.is_empty()),
            Self::Resolve | Self::Reopen => {
                change["thread"]["id"] == id
                    && change["thread"]["isResolved"] == matches!(self, Self::Resolve)
            }
        }
    }
}

pub(super) async fn bind(gh: &GhCli) -> Result<GhCli, Error> {
    let mut env = gh.env.clone();
    env.push(("GH_HOST".into(), "github.com".into()));
    if !env
        .iter()
        .any(|(key, value)| (key == "GH_TOKEN" || key == "GITHUB_TOKEN") && !value.is_empty())
    {
        let token = active_token(gh).await?;
        env.retain(|(k, _)| k != "GH_TOKEN" && k != "GITHUB_TOKEN");
        env.push(("GH_TOKEN".into(), token.into()));
    }
    Ok(GhCli { env })
}

async fn active_token(gh: &GhCli) -> Result<String, Error> {
    let help = auth_output(gh, &["auth", "token", "--help"]).await?;
    let mut args = vec!["auth", "token", "--hostname", "github.com"];
    if String::from_utf8_lossy(&help)
        .split_ascii_whitespace()
        .any(|token| token == "--no-refresh" || token.starts_with("--no-refresh["))
    {
        args.push("--no-refresh");
    }
    let bytes = auth_output(gh, &args).await?;
    let token = std::str::from_utf8(&bytes)
        .unwrap_or_default()
        .trim_end_matches(['\r', '\n']);
    if token.is_empty() || !token.bytes().all(|b| b.is_ascii_graphic()) {
        return Err(unavailable());
    }
    Ok(token.to_owned())
}

fn unavailable() -> Error {
    Error::Command {
        program: "gh",
        args: "auth token".into(),
        detail: "authentication unavailable".into(),
    }
}

async fn auth_output(gh: &GhCli, args: &[&str]) -> Result<Vec<u8>, Error> {
    use crate::proc::{Limits, finish};
    use std::process::Stdio;
    let child = gh
        .command(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(Error::io("start gh auth"))?;
    let result = Box::pin(finish(
        child,
        None,
        Limits {
            stdout: 16 * 1024,
            stderr: 0,
        },
    ))
    .await
    .map_err(Error::io("read gh authentication"))?;
    if !result.status.success() || result.stdout_overflow || result.stdout.is_empty() {
        return Err(unavailable());
    }
    Ok(result.stdout)
}

pub(super) async fn send(gh: &GhCli, id: &str, action: &Action) -> Result<(), Error> {
    let cmd = gh.command(["api", "graphql", "--input", "-"]);
    let input = serde_json::to_vec(&action.payload(id))?;
    let bytes = run_tool_with_stdin("gh", cmd, input).await?;
    if !action.acknowledged(id, &serde_json::from_slice(&bytes)?) {
        return Err(Error::Command {
            program: "gh",
            args: "api graphql".into(),
            detail: "thread update was not confirmed".into(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests;
