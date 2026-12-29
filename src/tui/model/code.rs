use super::Session;
use crate::store::{Store, status::DraftView};
use crate::tui::viewer::Viewer;
use ratatui::crossterm::event::KeyCode;

impl Session {
    pub(super) async fn attach_viewer(&mut self, store: &Store, draft: &DraftView) {
        self.action_report = None;
        self.diff_query = None;
        self.filter_menu = None;
        self.list_filters = super::Filters::default();
        self.viewer = match Viewer::open(store, draft, self.skin.colors.text.fg.is_some()).await {
            Ok(viewer) => viewer,
            Err(error) => {
                self.set_notice(format!("Diff unavailable: {error}"));
                None
            }
        };
    }

    pub(in crate::tui) async fn toggle_viewed(
        &mut self,
        store: &Store,
    ) -> Result<bool, crate::error::Error> {
        let Some(id) = self.draft_id() else {
            return Ok(false);
        };
        let Some(view) = &mut self.viewer else {
            self.set_notice("No saved patch for this draft.".into());
            return Ok(false);
        };
        let Some(file) = view.selected_file() else {
            self.set_notice("Select a file in the tree or switch to code with Tab.".into());
            return Ok(false);
        };
        let mark = !view.viewed.contains(&file);
        store.set_viewed(id, file, mark).await?;
        if mark {
            view.viewed.insert(file);
        } else {
            view.viewed.remove(&file);
        }
        Ok(false)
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
            if matches!(key, Tab | BackTab | Char('v' | 'f' | 't' | 'T' | '{' | '}')) {
                self.set_notice(
                    "Diff unavailable for this draft. Run review --force to capture it.".into(),
                );
                return true;
            }
            return false;
        };
        if matches!(key, Char('G' | 'H' | 'L' | 'V' | 'C')) {
            return false;
        }
        if view.in_tree() || key == Char('f') {
            if key == Char('?') {
                return false;
            }
            if let Err(message) = view.tree_key(key, &draft) {
                self.set_notice(message.into());
                return true;
            }
        } else if let Char(ch @ ('t' | 'T' | '{' | '}')) = key {
            if let Err(message) = view.jump(&draft, ch) {
                self.set_notice(message.into());
                return true;
            }
        } else if matches!(key, Tab | BackTab) || (view.active && key == Esc) {
            view.active = !view.active;
            view.follow(&draft, self.focus);
        } else if key == Char('v') {
            view.active = true;
            view.paired = !view.paired;
        } else if !view.active {
            return false;
        } else if !view.navigate(key, &draft) {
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
        if !view.in_tree()
            && view.active
            && let Some(i) = view.agent()
        {
            self.focus = i;
            self.scroll = 0;
        }
        self.panel_generation += 1;
        true
    }
}
