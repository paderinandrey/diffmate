use super::model::Session;
use super::viewer::{QueryPlace, hits::QueryHits};
use ratatui::crossterm::event::KeyCode;

const UNAVAILABLE: &str = "Diff unavailable for this draft. Run review --force to capture it.";

pub(super) enum DiffQuery {
    Prompt { text: String, anchor: QueryPlace },
    Matches(QueryHits),
}

impl Session {
    pub(super) fn diff_prompt_open(&self) -> bool {
        matches!(self.diff_query, Some(DiffQuery::Prompt { .. }))
    }

    pub(super) fn diff_query_key(&mut self, code: KeyCode) -> bool {
        if self.diff_prompt_open() {
            self.type_diff_query(code);
            return true;
        }
        if !self.on_draft() {
            return false;
        }
        match code {
            KeyCode::Char('/') => {
                self.open_diff_query();
                true
            }
            KeyCode::Char('n' | 'N') if matches!(self.diff_query, Some(DiffQuery::Matches(_))) => {
                self.jump_diff_query(code == KeyCode::Char('N'));
                true
            }
            _ => false,
        }
    }

    fn open_diff_query(&mut self) {
        let Some(anchor) = self
            .viewer
            .as_deref()
            .map(super::viewer::Viewer::query_place)
        else {
            self.set_notice(UNAVAILABLE.into());
            return;
        };
        self.diff_query = Some(DiffQuery::Prompt {
            text: String::new(),
            anchor,
        });
        self.set_notice("/".into());
    }

    fn type_diff_query(&mut self, code: KeyCode) {
        if code == KeyCode::Esc {
            self.diff_query = None;
            return;
        }
        if code == KeyCode::Enter {
            self.jump_diff_query(false);
            return;
        }
        let Some(DiffQuery::Prompt { text, .. }) = &mut self.diff_query else {
            return;
        };
        match code {
            KeyCode::Backspace => {
                text.pop();
            }
            KeyCode::Char(ch) => text.push(ch),
            _ => return,
        }
        let notice = format!("/{text}");
        self.set_notice(notice);
    }
}
