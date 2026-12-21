use super::{Purpose, Session};
use crate::{
    error::Error,
    gh::Action,
    store::{Store, thread_actions::Request},
    tui::{confirm::Confirm, threads::Offer},
};
use ratatui::crossterm::event::KeyCode;

impl Session {
    pub(in crate::tui) fn confirm_thread(
        &mut self,
        draft: i64,
        label: &str,
        head: &str,
        request: Request,
    ) {
        let thread = &request.thread;
        let author = thread
            .comments
            .first()
            .map_or("unknown", |c| c.author.as_str());
        let first = thread
            .comments
            .first()
            .and_then(|c| c.body.lines().next())
            .unwrap_or("");
        let path = thread.path.as_deref().unwrap_or("file");
        let place = thread
            .line
            .map_or_else(|| path.to_owned(), |n| format!("{path}:{n}"));
        let verb = request.action.label();
        let mut prompt = format!(
            "{verb} on {label} as @{}   {head:.12}\n{place}  {}  {}\n@{author}  {first:.160}",
            request.login,
            thread.side.as_deref().unwrap_or_default(),
            if thread.outdated { "outdated" } else { "" }
        );
        if let Action::Reply(text) = &request.action {
            prompt.push_str("\n\nYour reply\n");
            prompt.push_str(text);
        }
        self.show_confirm(Confirm {
            prompt,
            safe: "Cancel".into(),
            danger: verb.into(),
            highlighted_safe: true,
            purpose: Purpose::Thread(Box::new(Offer {
                draft,
                request,
                offset: 0.into(),
                visible: false.into(),
            })),
        });
    }

    pub(super) fn scroll_thread(&mut self, key: KeyCode) -> bool {
        let Some(Purpose::Thread(offer)) = self.confirm.as_ref().map(|c| &c.purpose) else {
            return false;
        };
        let n = offer.offset.get();
        offer.offset.set(match key {
            KeyCode::Down => n.saturating_add(1),
            KeyCode::Up => n.saturating_sub(1),
            KeyCode::PageDown => n.saturating_add(6),
            KeyCode::PageUp => n.saturating_sub(6),
            KeyCode::Home => 0,
            KeyCode::End => usize::MAX,
            _ => return false,
        });
        true
    }

    pub(super) async fn queue_action(&mut self, store: &Store, offer: Offer) -> Result<(), Error> {
        self.panel_generation += 1;
        if !offer.visible.get() || self.draft_id() != Some(offer.draft) {
            self.set_notice("Preview unavailable or draft changed. Nothing queued.".into());
        } else if let Some(id) = store
            .queue_thread_action(offer.draft, offer.request)
            .await?
        {
            self.set_notice("Thread action queued. Waiting for runner.".into());
            self.action_report = Some((id, "queued".into()));
        } else {
            self.set_notice("Draft changed or another action is pending. Nothing queued.".into());
        }
        Ok(())
    }
}
