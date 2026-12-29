use super::hits::{QueryHit, QueryHits};
use super::{Entry, Viewer};
use crate::store::status::DraftView;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Position {
    BeforeFile,
    Path,
    Line { row: usize, after: bool },
}

#[derive(Clone, Copy)]
pub(in crate::tui) struct QueryPlace {
    pub(super) file: usize,
    pub(super) position: Position,
}

impl Viewer {
    pub(in crate::tui) fn reveal_hit(&mut self, draft: &DraftView, hits: &QueryHits) {
        let hit = &hits.items[hits.index];
        self.tree = None;
        if self.expanded.take().is_some() || self.file != hit.file || self.entries.is_empty() {
            self.file = hit.file;
            self.rebuild(draft);
        }
        let entry = hit
            .row
            .and_then(|row| self.entries.iter().position(|e| code_row(e, row)))
            .unwrap_or(0);
        self.select(entry);
        self.horizontal = hit.column;
    }

    pub(super) fn on_hit(&self, hit: &QueryHit) -> bool {
        self.tree.is_none()
            && self.expanded.is_none()
            && self.file == hit.file
            && match hit.row {
                Some(row) => code_row(&self.entries[self.cursor], row),
                None => self.cursor == 0,
            }
    }
}

fn code_row(entry: &Entry, row: usize) -> bool {
    matches!(entry, Entry::Code(pair) if pair.left == Some(row) || pair.right == Some(row))
}

#[cfg(test)]
#[path = "search_tests.rs"]
mod tests;
