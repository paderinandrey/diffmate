use super::{model::Session, panel::Panel, post::Mode, viewer::source::valid};
use crate::{error::Error, git::Git, store::Store};
use tokio::time::{Duration, timeout};

pub(super) async fn open<H, G: Git>(
    session: &mut Session,
    store: &Store,
    mode: &Mode<'_, H, G>,
) -> Result<bool, Error> {
    let Some(draft) = session.displayed_draft().cloned() else {
        return Ok(false);
    };
    let Some(comparison) = store.comparison(draft.id).await? else {
        session.set_notice("No earlier successful review of this PR.".into());
        return Ok(false);
    };
    let patch = match (comparison.code_base.as_deref(), mode) {
        (None, _) => Err("No earlier review of a different commit.".to_owned()),
        (Some(base), Mode::On { git, paths, .. }) if valid(base) && valid(&draft.head) => {
            let pr = &session.rows[session.selected].pr;
            let repo = paths.repo_dir(&pr.owner, &pr.repo);
            match timeout(Duration::from_secs(5), git.diff(&repo, base, &draft.head)).await {
                Ok(Ok(bytes)) => Ok(bytes),
                Ok(Err(error)) => Err(format!("Local comparison unavailable: {error}")),
                Err(_) => Err("Local comparison timed out.".into()),
            }
        }
        _ => Err("Local comparison unavailable: missing pinned revisions.".into()),
    };
    let skin = session.skin;
    session.panel = Some(
        tokio::task::spawn_blocking(move || Panel::comparison(skin, &draft, &comparison, patch))
            .await?,
    );
    session.panel_generation += 1;
    Ok(false)
}
