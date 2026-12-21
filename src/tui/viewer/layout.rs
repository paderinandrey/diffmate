use super::{
    Viewer,
    arrange::{Pair, pairs},
};
use crate::store::status::DraftView;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Note {
    Agent(usize),
    Thread(usize),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Entry {
    Code(Pair),
    Inline(Note),
    Detached(usize),
    Empty,
}

impl Viewer {
    pub(super) fn rebuild(&mut self, draft: &DraftView) {
        self.entries = self.entries_for(self.file, draft);
    }

    pub(super) fn entries_for(&self, index: usize, draft: &DraftView) -> Vec<Entry> {
        let file = if index == self.file {
            self.current()
        } else {
            &self.files[index]
        };
        let mut notes: HashMap<(&str, u32), Vec<Note>> = HashMap::new();
        for (i, f) in draft.findings.iter().enumerate() {
            if self.filters.ai(&f.severity)
                && f.path.as_ref() == Some(&file.name)
                && let (Some(side), Some(n)) = (
                    f.side.as_deref(),
                    f.line.and_then(|v| u32::try_from(v).ok()),
                )
            {
                notes.entry((side, n)).or_default().push(Note::Agent(i));
            }
        }
        let mut detached = Vec::new();
        if self.show_threads
            && let Some(discussion) = &self.threads
        {
            for (i, t) in discussion.items.iter().enumerate() {
                if !self.filters.thread(t) {
                    continue;
                }
                if t.path.as_ref() != Some(&file.name) {
                    if index == 0 && !self.files.iter().any(|f| Some(&f.name) == t.path.as_ref()) {
                        detached.push(i);
                    }
                    continue;
                }
                if discussion.matched
                    && !t.outdated
                    && let (Some(side), Some(n)) = (t.side.as_deref(), t.line)
                {
                    notes.entry((side, n)).or_default().push(Note::Thread(i));
                } else {
                    detached.push(i);
                }
            }
        }
        let mut entries = Vec::new();
        for pair in pairs(&file.rows, self.layout == super::Layout::Paired) {
            entries.push(Entry::Code(pair));
            for (side, line) in [
                ("LEFT", pair.left.and_then(|i| file.rows[i].left)),
                ("RIGHT", pair.right.and_then(|i| file.rows[i].right)),
            ] {
                if let Some(n) = line
                    && let Some(items) = notes.remove(&(side, n))
                {
                    entries.extend(items.into_iter().map(Entry::Inline));
                }
            }
        }
        for item in notes.into_values().flatten() {
            if let Note::Thread(i) = item {
                detached.push(i);
            }
        }
        if entries.is_empty() {
            entries.push(Entry::Empty);
        }
        detached.sort_unstable();
        entries.extend(detached.into_iter().map(Entry::Detached));
        entries
    }
}
