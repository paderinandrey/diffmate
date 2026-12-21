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
    let pending = session.action_report.as_ref().and_then(|(id, state)| {
        matches!(state.as_str(), "queued" | "checking" | "sending").then_some(*id)
    });
    let Some(report) = store.thread_report(draft, pending).await? else {
        return Ok(());
    };
    let key = (report.id, report.state);
    if session.action_report.as_ref() == Some(&key) {
        return Ok(());
    }
    let succeeded = key.1 == "succeeded";
    session.action_report = Some(key);
    let mut message = format!("#{}  {}", report.id, report.message);
    if succeeded {
        refresh::run(session, store, mode, None).await?;
        if let Some(result) = session.notice() {
            message.push(' ');
            message.push_str(result);
        }
    }
    session.set_notice(message);
    Ok(())
}
