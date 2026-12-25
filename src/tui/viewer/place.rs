use super::search::QueryPlace;
use super::{Entry, Viewer};

impl Viewer {
    pub(in crate::tui) fn query_place(&self) -> QueryPlace {
        if self.expanded.is_some() || self.entries.is_empty() || self.cursor >= self.entries.len() {
            return QueryPlace::BeforeFile { file: self.file };
        }
        let row = self.entries[..=self.cursor].iter().rev().find_map(|entry| {
            let Entry::Code(pair) = entry else {
                return None;
            };
            pair.right.or(pair.left)
        });
        row.map_or(QueryPlace::BeforeFile { file: self.file }, |row| {
            QueryPlace::OnLine {
                file: self.file,
                row,
            }
        })
    }
}
