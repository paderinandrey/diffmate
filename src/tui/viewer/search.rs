use super::hits::{QueryHit, QueryHits};
use super::{Entry, Viewer};
use crate::store::status::DraftView;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Position {
    BeforeFile,
    Path,
    Line(usize),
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
        if self.expanded.take().is_some() || self.file != hit.place.file || self.entries.is_empty()
        {
            self.file = hit.place.file;
            self.rebuild(draft);
        }
        let entry = match hit.place.position {
            Position::Line(row) => self
                .entries
                .iter()
                .position(|e| code_row(e, row))
                .unwrap_or(0),
            Position::Path | Position::BeforeFile => 0,
        };
        self.select(entry);
        self.horizontal = hit.column;
    }

    pub(super) fn on_hit(&self, hit: &QueryHit) -> bool {
        self.expanded.is_none()
            && self.file == hit.place.file
            && match hit.place.position {
                Position::Line(row) => code_row(&self.entries[self.cursor], row),
                Position::Path | Position::BeforeFile => self.cursor == 0,
            }
    }
}

fn code_row(entry: &Entry, row: usize) -> bool {
    matches!(entry, Entry::Code(pair) if pair.left == Some(row) || pair.right == Some(row))
}

#[cfg(test)]
#[path = "search_tests.rs"]
mod tests;
