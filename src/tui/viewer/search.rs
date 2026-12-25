use super::file::File;
use super::hits::{self, line_text, match_at, path_matches, tree_order};
use super::{Entry, Viewer};
use crate::store::status::DraftView;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::tui) enum QueryPlace {
    BeforeFile { file: usize },
    OnPath { file: usize },
    OnLine { file: usize, row: usize },
}

pub(in crate::tui) struct QueryHit {
    pub file: usize,
    pub row: usize,
    pub column: Option<usize>,
    pub path: bool,
}

impl Viewer {
    pub(in crate::tui) fn query_hits(&self, needle: &str) -> Vec<QueryHit> {
        let mut hits = Vec::new();
        for file in tree_order(&self.files) {
            let item = &self.files[file];
            if path_matches(item, needle) {
                hits.push(QueryHit {
                    file,
                    row: 0,
                    column: None,
                    path: true,
                });
            }
            push_line_hits(&mut hits, file, item, needle);
        }
        hits
    }

    pub(in crate::tui) fn reveal_hit(&mut self, draft: &DraftView, hit: &QueryHit) {
        self.tree = None;
        self.expanded = None;
        self.file = hit.file;
        self.rebuild(draft);
        let entry = self
            .entries
            .iter()
            .position(|row| code_row(row, hit.row))
            .unwrap_or(0);
        self.select(entry);
        if let Some(column) = hit.column {
            self.horizontal = column;
        }
    }

    pub(in crate::tui) fn at_cursor(&self, file: usize, cursor: usize, horizontal: usize) -> bool {
        self.file == file && self.cursor == cursor && self.horizontal == horizontal
    }

    pub(in crate::tui) fn next_query_hit(
        &self,
        hits: &[QueryHit],
        place: QueryPlace,
        reverse: bool,
    ) -> Option<usize> {
        hits::next_hit(hits, &self.files, place, reverse)
    }

    pub(in crate::tui) fn file_index(&self) -> usize {
        self.file
    }

    pub(in crate::tui) fn cursor_index(&self) -> usize {
        self.cursor
    }

    pub(in crate::tui) fn horizontal_offset(&self) -> usize {
        self.horizontal
    }
}

fn push_line_hits(hits: &mut Vec<QueryHit>, file: usize, item: &File, needle: &str) {
    for (row, source) in item.rows.iter().enumerate() {
        if let Some(column) = match_at(&line_text(&source.code), needle) {
            hits.push(QueryHit {
                file,
                row,
                column: Some(column),
                path: false,
            });
        }
    }
}

fn code_row(row: &Entry, index: usize) -> bool {
    matches!(row, Entry::Code(pair) if pair.left == Some(index) || pair.right == Some(index))
}

#[cfg(test)]
#[path = "search_tests.rs"]
mod tests;
