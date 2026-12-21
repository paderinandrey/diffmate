use super::{Entry, Note, Viewer};
use crate::store::status::DraftView;
use ratatui::crossterm::event::KeyCode;

impl Viewer {
    pub(super) fn select(&mut self, cursor: usize) {
        self.active = true;
        self.cursor = cursor;
        self.scroll = 0;
        self.horizontal = 0;
        self.max_scroll = 0;
        if let Some(note) = self.note() {
            self.collapsed.remove(&note);
        }
        if let Some(i) = self.agent() {
            self.focus = Some(i);
        }
    }

    pub fn navigate(&mut self, key: KeyCode, draft: &DraftView) -> bool {
        use KeyCode::{Char, Down, End, Enter, Home, Left, PageDown, PageUp, Right, Up};
        let last = self.entries.len() - 1;
        let page = self.height.saturating_sub(2).max(1);
        match key {
            Char('g') => {
                self.show_threads = !self.show_threads;
                self.reflow(draft);
            }
            Char(',' | '.') => {
                let n = self.files.len();
                self.file = (self.file + if key == Char('.') { 1 } else { n - 1 }) % n;
                self.cursor = 0;
                self.horizontal = 0;
                self.expanded = None;
                self.rebuild(draft);
            }
            Enter => {
                if let Some(note) = self.note() {
                    if !self.collapsed.insert(note) {
                        self.collapsed.remove(&note);
                    }
                } else if matches!(self.entries.get(self.cursor + 1), Some(Entry::Inline(_))) {
                    self.cursor += 1;
                }
            }
            Home => self.cursor = 0,
            End => self.cursor = last,
            Down if self.scroll < self.max_scroll => {
                self.scroll += 1;
                return true;
            }
            Up if self.scroll > 0 => {
                self.scroll -= 1;
                return true;
            }
            Down => self.cursor = (self.cursor + 1).min(last),
            Up => self.cursor = self.cursor.saturating_sub(1),
            PageDown => self.cursor = (self.cursor + page).min(last),
            PageUp => self.cursor = self.cursor.saturating_sub(page),
            Right => self.horizontal = self.horizontal.saturating_add(12),
            Left => self.horizontal = self.horizontal.saturating_sub(12),
            _ => return false,
        }
        self.scroll = 0;
        if let Some(index) = self.agent() {
            self.focus = Some(index);
        }
        true
    }

    pub fn thread_state(&self) -> Option<bool> {
        let Note::Thread(n) = self.note()? else {
            return None;
        };
        Some(self.threads.as_ref()?.items[n].resolved)
    }

    pub fn selected_thread(&self) -> Result<crate::gh::Thread, &'static str> {
        let Some(Note::Thread(n)) = self.note() else {
            return Err("Select a GitHub thread first.");
        };
        let snapshot = self.threads.as_ref().ok_or("GitHub threads unavailable.")?;
        let t = &snapshot.items[n];
        if !snapshot.matched {
            return Err("Thread belongs to a different or unknown head. Refresh or review again.");
        }
        if t.id.as_deref().is_none_or(str::is_empty) {
            return Err("Missing GitHub thread ID. Press G to refresh.");
        }
        if t.incomplete || t.comments.is_empty() {
            return Err("Incomplete thread. Check it on GitHub.");
        }
        Ok(t.clone())
    }

    fn note(&self) -> Option<Note> {
        match self.entries[self.cursor] {
            Entry::Inline(note) => Some(note),
            Entry::Detached(i) => Some(Note::Thread(i)),
            _ => None,
        }
    }
}
