use crate::{
    error::Error,
    gh::Gh,
    store::Store,
    tui::{model::Session, post::Mode, refresh},
};
pub(in crate::tui) async fn follow<H: Gh, G>(
    session: &mut Session,
    store: &Store,
    mode: &Mode<'_, H, G>,
) -> Result<(), Error> {
    if session.confirming() || session.filter_menu.is_some() || session.panel.is_some() {
        return Ok(());
    }
    let Some(draft) = session.draft_id() else {
        return Ok(());
    };
    let Some(report) = store.thread_report(draft).await? else {
        return Ok(());
    };
    let key = (report.id, report.state);
    if session.action_report.as_ref() == Some(&key) {
        return Ok(());
    }
    let last = session.action_report.replace(key.clone());
    let mut message = report.message;
    if key.1 == "succeeded" {
        if last.is_some_and(|old| old.0 == key.0) {
            refresh::run(session, store, mode, None).await?;
            if let Some(result) = session.notice() {
                message.push(' ');
                message.push_str(result);
            }
        } else {
            message.push_str(" Press G for the latest discussions.");
        }
    }
    session.set_notice(message);
    Ok(())
}
