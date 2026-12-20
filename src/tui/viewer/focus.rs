use super::{Entry, Layout, Note, Viewer};
use crate::store::status::DraftView;
impl Viewer {
    pub fn request_follow(&mut self) {
        self.focus = None;
    }

    pub fn align(&mut self, draft: &DraftView, focus: usize) {
        if self.focus != Some(focus) && !self.follow(draft, focus) {
            self.active = false;
            self.cursor = 0;
            self.scroll = 0;
        }
    }

    pub fn follow(&mut self, draft: &DraftView, index: usize) -> bool {
        self.focus = Some(index);
        let target = draft
            .findings
            .get(index)
            .filter(|f| f.line.is_some())
            .and_then(|f| {
                self.files
                    .iter()
                    .position(|file| Some(&file.name) == f.path.as_ref())
            });
        if let Some(file) = target
            && self.file != file
        {
            self.file = file;
            self.expanded = None;
            self.entries.clear();
        }
        if self.entries.is_empty() {
            self.rebuild(draft);
        }
        let note = Note::Agent(index);
        let Some(at) = self.entries.iter().position(|e| *e == Entry::Inline(note)) else {
            return false;
        };
        self.cursor = at;
        self.scroll = 0;
        self.horizontal = 0;
        self.collapsed.remove(&note);
        true
    }

    pub(super) fn reflow(&mut self, draft: &DraftView) {
        let selected = self.entries.get(self.cursor).copied();
        self.rebuild(draft);
        self.cursor = selected
            .and_then(|item| {
                self.entries.iter().position(|row| match (item, *row) {
                    (Entry::Code(a), Entry::Code(b)) => {
                        a.left.is_some() && a.left == b.left
                            || a.right.is_some() && a.right == b.right
                    }
                    _ => item == *row,
                })
            })
            .unwrap_or_else(|| self.cursor.min(self.entries.len() - 1));
        self.scroll = 0;
    }

    pub fn resize(&mut self, draft: &DraftView, width: u16) {
        let layout = if self.paired && width >= 76 {
            Layout::Paired
        } else {
            Layout::Unified
        };
        if self.layout != layout {
            self.layout = layout;
            self.reflow(draft);
        }
    }

    pub fn agent(&self) -> Option<usize> {
        match self.entries.get(self.cursor) {
            Some(Entry::Inline(Note::Agent(i))) => Some(*i),
            _ => None,
        }
    }
}
