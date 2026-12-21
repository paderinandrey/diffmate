use super::{Filters, Menu, Session};
use crate::store::records::Threads;
use ratatui::crossterm::event::KeyCode;

impl Session {
    pub(in crate::tui) fn filters(&self) -> &Filters {
        self.viewer
            .as_ref()
            .map_or(&self.list_filters, |v| &v.filters)
    }

    pub(in crate::tui) fn threads(&self) -> Option<&Threads> {
        self.viewer.as_ref()?.threads.as_ref()
    }

    pub(super) fn visible(&self, i: usize) -> bool {
        self.displayed_draft()
            .and_then(|d| d.findings.get(i))
            .is_none_or(|f| self.filters().ai(&f.severity))
    }

    pub(super) fn visible_edge(&self, last: bool) -> usize {
        let mut indices = 0..self.span();
        if last {
            indices.rfind(|&i| self.visible(i))
        } else {
            indices.find(|&i| self.visible(i))
        }
        .unwrap_or_else(|| self.span())
    }

    pub(super) fn move_finding(&mut self, forward: bool) {
        let next = if forward {
            (self.focus + 1..self.span()).find(|&i| self.visible(i))
        } else {
            (0..self.focus).rfind(|&i| self.visible(i))
        };
        if let Some(i) = next {
            self.focus = i;
            self.scroll = 0;
        }
    }

    fn apply_filters(&mut self, filters: Filters) {
        let Some(draft) = self.displayed_draft().cloned() else {
            return;
        };
        if &filters == self.filters() {
            return;
        }
        if self.focus >= self.span()
            || draft
                .findings
                .get(self.focus)
                .is_some_and(|f| !filters.ai(&f.severity))
        {
            self.focus = draft
                .findings
                .iter()
                .position(|f| filters.ai(&f.severity))
                .unwrap_or(draft.findings.len());
        }
        self.scroll = 0;
        if let Some(view) = &mut self.viewer {
            view.apply_filters(filters, &draft, self.focus);
        } else {
            self.list_filters = filters;
        }
    }

    pub(super) fn filter_key(&mut self, key: KeyCode) -> bool {
        use KeyCode::{Char, Enter, Esc};
        if !self.on_draft() {
            return false;
        }
        if let Some(mut menu) = self.filter_menu.take() {
            match key {
                Esc | Char('F') => {}
                Enter => self.apply_filters(menu.pending),
                _ => {
                    menu.change(key);
                    self.filter_menu = Some(menu);
                }
            }
        } else if key == Char('F') {
            self.filter_menu = Some(Menu::new(self.filters(), self.threads()));
        } else if key == Char('0') && self.filters().active() {
            self.apply_filters(Filters::default());
        } else {
            return false;
        }
        self.panel_generation += 1;
        true
    }
}
