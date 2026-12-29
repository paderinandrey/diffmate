use super::arrange::pairs;
use super::file::File;
use super::search::{Position, QueryPlace};
use super::{Layout, Viewer};
use unicode_width::UnicodeWidthStr;

pub(super) struct QueryHit {
    pub(super) file: usize,
    pub(super) row: Option<usize>,
    paired_row: usize,
    pub(super) column: usize,
}

impl QueryHit {
    fn position(&self, layout: Layout) -> Position {
        match self.row {
            None => Position::Path,
            Some(row) => Position::Line {
                row: if layout == Layout::Paired {
                    self.paired_row
                } else {
                    row
                },
                after: false,
            },
        }
    }
}

pub(in crate::tui) struct QueryHits {
    pub(super) items: Vec<QueryHit>,
    pub(super) index: usize,
    file_rank: Vec<usize>,
    layout: Layout,
}

impl Viewer {
    pub(in crate::tui) fn query_hits(&self, needle: &str, anchor: QueryPlace) -> Option<QueryHits> {
        let needle = needle.to_ascii_lowercase();
        let mut text = String::new();
        let mut items = Vec::new();
        let mut file_rank = vec![0; self.files.len()];
        for (rank, file) in tree_order(&self.files).enumerate() {
            file_rank[file] = rank;
            let item = &self.files[file];
            if [item.old.as_deref(), item.new.as_deref()]
                .into_iter()
                .flatten()
                .any(|path| {
                    text.clear();
                    text.push_str(path);
                    text.make_ascii_lowercase();
                    text.contains(&needle)
                })
            {
                items.push(QueryHit {
                    file,
                    row: None,
                    paired_row: 0,
                    column: 0,
                });
            }
            let start = items.len();
            for pair in pairs(&item.rows, true) {
                for row in pair.sources() {
                    text.clear();
                    for span in &item.rows[row].code.spans {
                        text.push_str(&span.content);
                    }
                    text.make_ascii_lowercase();
                    if let Some(byte) = text.find(&needle) {
                        items.push(QueryHit {
                            file,
                            row: Some(row),
                            paired_row: pair.left.unwrap_or(row),
                            column: text[..byte].width(),
                        });
                    }
                }
            }
            if self.layout == Layout::Unified {
                items[start..].sort_unstable_by_key(|hit| hit.row);
            }
        }
        if items.is_empty() {
            return None;
        }
        let mut hits = QueryHits {
            items,
            index: 0,
            file_rank,
            layout: self.layout,
        };
        hits.seek(anchor, false);
        Some(hits)
    }
}

impl QueryHits {
    pub(in crate::tui) fn counter(&self) -> String {
        format!("{} of {}", self.index + 1, self.items.len())
    }

    pub(in crate::tui) fn advance(&mut self, view: &Viewer, reverse: bool) {
        if self.layout != view.layout {
            let key =
                |hit: &QueryHit| (self.file_rank[hit.file], hit.position(view.layout), hit.row);
            let current = key(&self.items[self.index]);
            self.items.sort_unstable_by_key(key);
            self.index = self.items.partition_point(|hit| key(hit) < current);
            self.layout = view.layout;
        }
        if !view.on_hit(&self.items[self.index]) {
            self.seek(view.query_place(), reverse);
            return;
        }
        if reverse {
            self.index = self.index.checked_sub(1).unwrap_or(self.items.len() - 1);
        } else {
            self.index = (self.index + 1) % self.items.len();
        }
    }

    fn seek(&mut self, place: QueryPlace, reverse: bool) {
        let rank = |hit: &QueryHit| (self.file_rank[hit.file], hit.position(self.layout));
        let here = (self.file_rank[place.file], place.position);
        self.index = if reverse {
            self.items
                .partition_point(|hit| rank(hit) < here)
                .checked_sub(1)
                .unwrap_or(self.items.len() - 1)
        } else {
            self.items.partition_point(|hit| rank(hit) <= here) % self.items.len()
        };
    }
}

fn tree_order(files: &[File]) -> impl Iterator<Item = usize> {
    let mut paths: Vec<_> = files
        .iter()
        .enumerate()
        .map(|(index, file)| {
            let parts: Vec<&str> = if file.old.is_none() && file.new.is_none() {
                vec![file.name.as_str()]
            } else {
                file.name.split('/').collect()
            };
            (parts, index)
        })
        .collect();
    paths.sort_unstable();
    paths.into_iter().map(|(_, index)| index)
}
