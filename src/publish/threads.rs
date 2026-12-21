use super::checks::pending_review_of_mine;
use crate::{
    error::Error,
    gh::{Gh, read_with_timeout},
    store::{Store, patch::Patch, thread_actions::Request},
};
use std::time::Duration;

async fn verify(gh: &impl Gh, patch: &Patch, request: &Request) -> Result<(), &'static str> {
    let id = request
        .thread
        .id
        .as_deref()
        .filter(|s| !s.is_empty())
        .ok_or("Missing thread ID. Press G.")?;
    let login = read_with_timeout("viewer", gh.current_login())
        .await
        .map_err(|_| "Cannot verify GitHub identity.")?;
    if login != request.login {
        return Err("GitHub account changed. Confirm again.");
    }
    let reviews = read_with_timeout("reviews", gh.list_my_reviews(&patch.pr))
        .await
        .map_err(|_| "Cannot check pending reviews.")?;
    if pending_review_of_mine(&reviews, &login) {
        return Err("You have a pending review on GitHub.");
    }
    let discussion = read_with_timeout("threads", gh.discussion(&patch.pr))
        .await
        .map_err(|_| "Cannot check GitHub discussions.")?;
    if discussion.head.as_deref() != Some(&patch.head) {
        return Err("PR head changed. Press G to refresh.");
    }
    let mut rows = discussion
        .threads
        .into_iter()
        .filter(|t| t.id.as_deref() == Some(id));
    let mut live = rows.next().ok_or("Thread no longer available. Press G.")?;
    let access = std::mem::take(&mut live.access);
    if rows.next().is_some() || live.incomplete || live != request.thread {
        return Err("Thread changed or incomplete. Press G and check GitHub.");
    }
    if !request.action.allowed(live.resolved, &access) {
        return Err("GitHub did not grant permission for this action.");
    }
    Ok(())
}

pub(super) async fn serve(store: &Store, gh: &impl Gh) -> Result<bool, Error> {
    let Some(work) = store.claim_thread_action().await? else {
        return Ok(false);
    };
    let id = work.id;
    let request = work.request;
    let checked = match store.patch(work.draft).await? {
        Some(patch) => Box::pin(verify(gh, &patch, &request)).await,
        None => Err("Draft no longer available."),
    };
    let problem = match checked {
        Err(problem) => Some(problem),
        Ok(()) if !store.begin_thread_send(id).await? => Some("A newer draft is available."),
        Ok(()) => None,
    };
    if let Some(problem) = problem {
        store
            .change_action(id, "checking", "failed", format!("{problem} Nothing sent."))
            .await?;
        return Ok(true);
    }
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
