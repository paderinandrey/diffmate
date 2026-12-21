use super::{Entry, Viewer};
use crate::{store::status::DraftView, tui::filters::Filters};

impl Viewer {
    pub fn apply_filters(&mut self, filters: Filters, draft: &DraftView, focus: usize) {
        let selected = self.entries[self.cursor];
        let previous_code = self.entries[..=self.cursor]
            .iter()
            .rev()
            .find(|r| matches!(r, Entry::Code(_)))
            .copied();
        let follow = !self.active || self.agent().is_some();
        if filters.github() {
            self.show_threads = true;
        }
        self.filters = filters;
        self.rebuild(draft);
        self.cursor = self
            .entries
            .iter()
            .position(|&e| e == selected)
            .or_else(|| previous_code.and_then(|code| self.entries.iter().position(|&e| e == code)))
            .unwrap_or(0);
        self.scroll = 0;
        self.max_scroll = 0;
        self.focus = Some(focus);
        if follow
            && self.agent() != Some(focus)
            && draft.findings.get(focus).is_some_and(|f| f.line.is_some())
        {
            self.follow(draft, focus);
        }
        self.recount(draft);
    }
}
