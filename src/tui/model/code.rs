use super::Session;
use crate::store::{Store, status::DraftView};
use crate::tui::viewer::Viewer;
use ratatui::crossterm::event::KeyCode;

impl Session {
    pub(super) async fn attach_viewer(&mut self, store: &Store, draft: &DraftView) {
        self.viewer = match Viewer::open(store, draft, self.skin.colors.text.fg.is_some()).await {
            Ok(viewer) => viewer,
            Err(error) => {
                self.set_notice(format!("Diff unavailable: {error}"));
                None
            }
        };
    }

    pub(in crate::tui) fn in_diff(&self) -> bool {
        self.viewer.as_ref().is_some_and(|v| v.active)
    }

    pub(super) fn diff_key(&mut self, key: KeyCode) -> bool {
        use KeyCode::{BackTab, Char, Esc, Tab};
        let Some(draft) = self.displayed_draft().cloned() else {
            return false;
        };
        let Some(view) = self.viewer.as_mut() else {
            if matches!(key, Tab | BackTab | Char('v')) {
                self.set_notice(
                    "Diff unavailable for this draft. Run review --force to capture it.".into(),
                );
                return true;
            }
            return false;
        };
        if matches!(key, Tab | BackTab) || (view.active && key == Esc) {
            view.active = !view.active;
            view.follow(&draft, self.focus);
        } else if key == Char('v') {
            view.active = true;
            view.paired = !view.paired;
        } else if !view.active {
            return false;
        } else if view.navigate(key, &draft) {
            if let Some(i) = view.agent() {
                self.focus = i;
                self.scroll = 0;
            }
        } else {
            match key {
                Char('k' | 'd' | 'e') if view.agent() != Some(self.focus) => {
                    self.set_notice("Select an AI finding to keep, drop or edit it.".into());
                    return true;
                }
                Char('a' | 'r' | 'c' | 'K' | 'i' | 'x' | 'u' | 'b' | 'n' | 'y') => {
                    self.set_notice("Tab returns to the draft for review actions.".into());
                    return true;
                }
                Char('[' | ']') => view.request_follow(),
                _ => {}
            }
            return false;
        }
        self.panel_generation += 1;
        true
    }
}
