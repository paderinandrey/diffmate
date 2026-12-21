use super::{LiveReader, keys, model::Session, post::Mode};
use crate::{
    error::Error,
    gh::{Discussion, Gh, READ_TIMEOUT},
    pr_url::PrRef,
    store::Store,
};
use ratatui::crossterm::event::KeyCode;

enum Read {
    Done(Discussion),
    Notice(&'static str),
    Quit,
}

async fn read(gh: &impl Gh, pr: &PrRef, reader: Option<LiveReader<'_>>) -> Result<Read, Error> {
    let request = async {
        match tokio::time::timeout(READ_TIMEOUT, gh.discussion(pr)).await {
            Ok(Ok(d)) => Read::Done(d),
            Ok(Err(_)) => Read::Notice("Refresh failed. Check GitHub access. Threads unchanged."),
            Err(_) => Read::Notice("Refresh timed out. Threads unchanged."),
        }
    };
    let Some((_, keys)) = reader else {
        return Ok(request.await);
    };
    tokio::pin!(request);
    loop {
        tokio::select! {
            biased;
            done = &mut request => return Ok(done),
            incoming = keys.recv() => {
                let Some(event) = incoming.ok_or_else(super::key_stopped)?? else {continue};
                if keys::quits(&event.key) {return Ok(Read::Quit)}
                if event.key.code == KeyCode::Esc {return Ok(Read::Notice("Refresh cancelled."))}
            }
        }
    }
}

pub(super) async fn run<H: Gh, G>(
    session: &mut Session,
    store: &Store,
    mode: &Mode<'_, H, G>,
    reader: Option<LiveReader<'_>>,
) -> Result<bool, Error> {
    let Mode::On {
        gh, paint_runner, ..
    } = *mode
    else {
        return Ok(false);
    };
    let Some(intent) = session.intent() else {
        return Ok(false);
    };
    if session.viewer.is_none() {
        session.set_notice("Refresh unavailable for a draft without a saved diff.".into());
        return Ok(false);
    }
    session.panel_generation += 1;
    session.set_notice("Refreshing GitHub threads...  Esc cancel".into());
    if let Some(paint) = paint_runner {
        paint(session, false)?;
    }
    let started = crate::store::now_ms();
    let result = read(gh, &intent.pr, reader).await?;
    session.panel_generation += 1;
    session.clear_notice();
    let found = match result {
        Read::Quit => return Ok(true),
        Read::Notice(message) => {
            session.set_notice(message.into());
            return Ok(false);
        }
        Read::Done(found) => found,
    };
    let Some(head) = found
        .head
        .as_deref()
        .filter(|s| super::viewer::source::valid(s))
    else {
        session.set_notice("Refresh failed. Missing PR head. Threads unchanged.".into());
        return Ok(false);
    };
    let current = store
        .observe_discussion_head(intent.target, head.to_owned(), started)
        .await?;
    session.reload_rows(store).await?;
    session.reload(store).await?;
    if !current || session.draft_id() != Some(intent.displayed.id) {
        session.set_notice("Draft or PR head changed during refresh. Press G to retry.".into());
        return Ok(false);
    }
    if let Some(view) = &mut session.viewer {
        let snapshot = crate::context::thread_snapshot(found, &intent.displayed.head);
        let message = view.refresh(&intent.displayed, snapshot);
        session.set_notice(message);
    }
    Ok(false)
}
