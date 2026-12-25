use super::Session;
use crate::error::Error;
use crate::tui::panel::Panel;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

impl Session {
    pub(in crate::tui) fn navigate(&mut self, key: KeyEvent) -> Result<bool, Error> {
        if self.scroll_thread(key.code) {
            return Ok(true);
        }
        if self.confirming()
            || key
                .modifiers
                .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SUPER)
        {
            return Ok(false);
        }
        if self.search.is_some() {
            self.type_search(key.code);
            return Ok(true);
        }
        if self.diff_prompt_open() {
            self.diff_query_key(key.code);
            return Ok(true);
        }
        if crate::tui::keys::quits(&key) {
            return Ok(false);
        }
        if let Some(panel) = &mut self.panel {
            if panel.handle(key.code, self.view_width, self.view_height) {
                self.close_panel();
            }
            return Ok(true);
        }
        if self.filter_menu.is_none() && self.diff_query_key(key.code) {
            return Ok(true);
        }
        if self.filter_key(key.code) || self.diff_key(key.code) {
            return Ok(true);
        }
        match key.code {
            KeyCode::Char('/') if !self.on_draft() => {
                self.search = Some(super::super::search::Search::default());
            }
            KeyCode::Char('?') => self.panel = Some(Panel::help(self.skin)),
            KeyCode::Char('p') if self.on_draft() => {
                if let Some((draft, _)) = self.draft() {
                    self.panel = Some(Panel::preview(self.skin, draft)?);
                }
            }
            KeyCode::Char('[' | ']') if self.on_draft() => {
                self.undecided(key.code == KeyCode::Char(']'));
                return Ok(true);
            }
            KeyCode::Home | KeyCode::End => {
                let index = if key.code == KeyCode::Home {
                    0
                } else {
                    self.span().saturating_sub(1)
                };
                if self.on_draft() {
                    self.focus = self.visible_edge(key.code == KeyCode::End);
                    self.scroll = 0;
                } else {
                    self.selected = index;
                }
                return Ok(true);
            }
            KeyCode::Char('j') if !self.on_draft() => {
                self.move_down();
                return Ok(true);
            }
            KeyCode::Char('k') if !self.on_draft() => {
                self.move_up();
                return Ok(true);
            }
            _ => return Ok(false),
        }
        self.panel_generation += 1;
        Ok(true)
    }

    pub(super) fn close_panel(&mut self) {
        if self.panel.take().is_some() {
            self.panel_generation += 1;
        }
    }

    fn undecided(&mut self, next: bool) {
        let Some((draft, focus)) = self.draft() else {
            return;
        };
        let n = draft.findings.len();
        let start = focus.min(n);
        let found = (1..=n)
            .map(|step| {
                if next {
                    (focus.min(n.saturating_sub(1)) + step) % n
                } else {
                    (start + n - step) % n
                }
            })
            .find(|&i| draft.findings[i].decision == "undecided" && self.visible(i));
        if let Some(index) = found {
            self.focus = index;
            self.scroll = 0;
        } else {
            let notice = if self.filters().hides_undecided(draft) {
                "No visible undecided findings. Press 0 to reset filters."
            } else {
                "No undecided findings."
            };
            self.set_notice(notice.into());
        }
    }
}
