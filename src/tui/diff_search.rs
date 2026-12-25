use super::model::Session;
use super::viewer::QueryPlace;
use ratatui::crossterm::event::KeyCode;

const UNAVAILABLE: &str = "Diff unavailable for this draft. Run review --force to capture it.";

pub(super) struct DiffQuery {
    pub(super) text: String,
    pub(super) open: bool,
    pub(super) remembered: bool,
    pub(super) anchor: QueryPlace,
    pub(super) landed: Option<Landed>,
}

pub(super) struct Landed {
    pub(super) file: usize,
    pub(super) cursor: usize,
    pub(super) horizontal: usize,
    pub(super) place: QueryPlace,
}

impl Session {
    pub(super) fn diff_prompt_open(&self) -> bool {
        self.diff_query.as_ref().is_some_and(|query| query.open)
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
            KeyCode::Char('n' | 'N')
                if self
                    .diff_query
                    .as_ref()
                    .is_some_and(|query| query.remembered) =>
            {
                self.step_diff_query(code == KeyCode::Char('N'));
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
        self.diff_query = Some(DiffQuery {
            text: String::new(),
            open: true,
            remembered: false,
            anchor,
            landed: None,
        });
        self.set_notice("/".into());
    }

    fn type_diff_query(&mut self, code: KeyCode) {
        if code == KeyCode::Esc {
            self.diff_query = None;
            return;
        }
        if code == KeyCode::Enter {
            self.commit_diff_query();
            return;
        }
        let Some(query) = self.diff_query.as_mut() else {
            return;
        };
        match code {
            KeyCode::Backspace => {
                query.text.pop();
            }
            KeyCode::Char(ch) => query.text.push(ch),
            _ => return,
        }
        let text = self
            .diff_query
            .as_ref()
            .map_or(String::new(), |query| query.text.clone());
        self.set_notice(format!("/{text}"));
    }
}
