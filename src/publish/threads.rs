use super::checks::pending_review_of_mine;
use crate::{
    error::Error,
    gh::{Gh, read_with_timeout},
    store::{Store, patch::Patch, thread_actions::Request},
};
use std::time::Duration;

#[derive(Debug, thiserror::Error)]
enum Blocked {
    #[error("{0}")]
    Refused(&'static str),
    #[error("{0}")]
    Check(&'static str, #[source] Error),
}

impl Blocked {
    fn report(&self) -> String {
        let Self::Check(step, error) = self else {
            return self.to_string();
        };
        let reason = match error {
            Error::Command { detail, .. } if detail.contains("timed out") => "request timed out",
            Error::Command { detail, .. }
                if detail.contains("authentication") || detail.contains("401") =>
            {
                "authentication failed"
            }
            Error::Command { detail, .. } if detail.contains("403") => "access denied",
            Error::Io { .. } => "GitHub CLI I/O error",
            Error::Json(_) => "invalid GitHub response",
            _ => "GitHub CLI failed",
        };
        format!("{step} ({reason}).")
    }
}

async fn verify<H: Gh>(gh: &H, patch: &Patch, request: &Request) -> Result<Option<H>, Blocked> {
    use Blocked::{Check, Refused};
    let client = read_with_timeout("account binding", gh.thread_client())
        .await
        .map_err(|e| Check("Cannot bind GitHub account", e))?;
    let gh = client.as_ref().unwrap_or(gh);
    let id = request
        .thread
        .id
        .as_deref()
        .filter(|s| !s.is_empty())
        .ok_or(Refused("Missing thread ID. Press G."))?;
    let login = read_with_timeout("viewer", gh.current_login())
        .await
        .map_err(|e| Check("Cannot verify GitHub identity", e))?;
    if login != request.login {
        return Err(Refused("GitHub account changed. Confirm again."));
    }
    let reviews = read_with_timeout("reviews", gh.list_my_reviews(&patch.pr))
        .await
        .map_err(|e| Check("Cannot check pending reviews", e))?;
    if pending_review_of_mine(&reviews, &login) {
        return Err(Refused("You have a pending review on GitHub."));
    }
    let discussion = read_with_timeout("threads", gh.discussion(&patch.pr))
        .await
        .map_err(|e| Check("Cannot check GitHub discussions", e))?;
    if discussion.head.as_deref() != Some(&patch.head) {
        return Err(Refused("PR head changed. Press G to refresh."));
    }
    let mut rows = discussion
        .threads
        .into_iter()
        .filter(|t| t.id.as_deref() == Some(id));
    let mut live = rows
        .next()
        .ok_or(Refused("Thread no longer available. Press G."))?;
    let access = std::mem::take(&mut live.access);
    if rows.next().is_some() || live.incomplete || live != request.thread {
        return Err(Refused(
            "Thread changed or incomplete. Press G and check GitHub.",
        ));
    }
    if !request.action.allowed(live.resolved, &access) {
        return Err(Refused("GitHub did not grant permission for this action."));
    }
    Ok(client)
}

pub(super) async fn serve(store: &Store, gh: &impl Gh) -> Result<bool, Error> {
    let Some(work) = store.claim_thread_action().await? else {
        return Ok(false);
    };
    let id = work.id;
    let request = work.request;
    let checked = match store.patch(work.draft).await? {
        Some(patch) => Box::pin(verify(gh, &patch, &request)).await,
        None => Err(Blocked::Refused("Draft no longer available.")),
    };
    let client = match checked {
        Ok(client) if store.begin_thread_send(id).await? => client,
        other => {
            let problem = other
                .err()
                .unwrap_or(Blocked::Refused("A newer draft is available."));
            store
                .change_action(
                    id,
                    "checking",
                    "failed",
                    format!("{} Nothing sent.", problem.report()),
                )
                .await?;
            return Ok(true);
        }
    };
    let gh = client.as_ref().unwrap_or(gh);
    let thread = request
        .thread
        .id
        .as_deref()
        .ok_or(rusqlite::Error::InvalidQuery)?;
    let result = tokio::time::timeout(
        Duration::from_secs(15),
        gh.update_thread(thread, &request.action),
    )
    .await;
    let (state, message) = match result {
        Ok(Ok(())) => (
            "succeeded",
            format!("{} confirmed by GitHub.", request.action.label()),
        ),
        _ => (
            "unknown",
            "Thread update unconfirmed. Check GitHub before retrying.".to_owned(),
        ),
    };
    store.change_action(id, "sending", state, message).await?;
    Ok(true)
}
