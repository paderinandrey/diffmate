mod follow;
mod preview;
use super::{LiveReader, model::Session, post::Mode};
use crate::{
    error::Error,
    gh::{Action, Gh, read_with_timeout},
    store::thread_actions::Request,
};
pub(super) use follow::follow;
pub(super) use preview::preview;

pub(super) struct Offer {
    pub draft: i64,
    pub request: Request,
    pub offset: std::cell::Cell<usize>,
    pub visible: std::cell::Cell<bool>,
}

pub(super) async fn start<H: Gh, G>(
    session: &mut Session,
    mode: &Mode<'_, H, G>,
    reader: Option<LiveReader<'_>>,
    reply: bool,
) -> Result<bool, Error> {
    let Mode::On { gh, .. } = *mode else {
        return Ok(false);
    };
    let Some(intent) = session.intent() else {
        return Ok(false);
    };
    let Some(view) = &session.viewer else {
        return Ok(false);
    };
    let thread = match view.selected_thread() {
        Ok(t) => t,
        Err(message) => {
            session.set_notice(message.into());
            return Ok(false);
        }
    };
    session.panel_generation += 1;
    let Ok(login) = read_with_timeout("viewer", gh.current_login()).await else {
        session.set_notice("Cannot verify GitHub account. Nothing sent.".into());
        return Ok(false);
    };
    let action = if reply {
        let text = if let Some((gate, keys)) = reader {
            super::pause_for_editor(gate, keys, async {
                let result = session.compose_reply().await;
                super::discard_pending_keys();
                result
            })
            .await?
        } else {
            session.compose_reply().await?
        };
        let Some(text) = text else { return Ok(false) };
        Action::Reply(text)
    } else if thread.resolved {
        Action::Reopen
    } else {
        Action::Resolve
    };
    session.confirm_thread(
        intent.displayed.id,
        &intent.pr.label(),
        &intent.displayed.head,
        Request {
            login,
            thread,
            action,
        },
    );
    Ok(false)
}
