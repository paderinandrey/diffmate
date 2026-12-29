use super::Viewer;
use super::file::File;
use super::search::{Position, QueryPlace};
use unicode_width::UnicodeWidthStr;

pub(super) struct QueryHit {
    pub(super) place: QueryPlace,
    pub(super) column: usize,
}

pub(in crate::tui) struct QueryHits {
    pub(super) items: Vec<QueryHit>,
    pub(super) index: usize,
    file_rank: Vec<usize>,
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
                    place: QueryPlace {
                        file,
                        position: Position::Path,
                    },
                    column: 0,
                });
            }
            for (row, source) in item.rows.iter().enumerate() {
                text.clear();
                for span in &source.code.spans {
                    text.push_str(&span.content);
                }
                text.make_ascii_lowercase();
                if let Some(byte) = text.find(&needle) {
                    items.push(QueryHit {
                        place: QueryPlace {
                            file,
                            position: Position::Line(row),
                        },
                        column: text[..byte].width(),
                    });
                }
            }
        }
        if items.is_empty() {
            return None;
        }
        let mut hits = QueryHits {
            items,
            index: 0,
            file_rank,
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
        let rank = |place: QueryPlace| (self.file_rank[place.file], place.position);
        let here = rank(place);
        self.index = if reverse {
            self.items
                .partition_point(|hit| rank(hit.place) < here)
                .checked_sub(1)
                .unwrap_or(self.items.len() - 1)
        } else {
            self.items.partition_point(|hit| rank(hit.place) <= here) % self.items.len()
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
