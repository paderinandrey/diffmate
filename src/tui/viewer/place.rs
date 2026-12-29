use super::search::{Position, QueryPlace};
use super::{Entry, Viewer};

impl Viewer {
    pub(in crate::tui) fn query_place(&self) -> QueryPlace {
        let position = if self.expanded.is_some() {
            Position::BeforeFile
        } else {
            self.entries
                .get(..=self.cursor)
                .and_then(|rows| rows.iter().rev().find_map(code_index))
                .map_or(Position::BeforeFile, Position::Line)
        };
        QueryPlace {
            file: self.file,
            position,
        }
    }
}

fn code_index(entry: &Entry) -> Option<usize> {
    if let Entry::Code(pair) = entry {
        pair.right.or(pair.left)
    } else {
        None
    }
}
