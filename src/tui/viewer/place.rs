use super::arrange::pairs;
use super::file::Source;
use super::search::{Position, QueryPlace};
use super::{Entry, Layout, Viewer};

impl Viewer {
    pub(in crate::tui) fn query_place(&self) -> QueryPlace {
        if let Some(file) = self.tree.as_ref().and_then(super::tree::Tree::search_file) {
            return QueryPlace {
                file,
                position: Position::BeforeFile,
            };
        }
        QueryPlace {
            file: self.file,
            position: self.cursor_position(),
        }
    }

    fn cursor_position(&self) -> Position {
        let Some(entries) = self.entries.get(..=self.cursor) else {
            return Position::BeforeFile;
        };
        let Some(row) = entries.iter().rev().find_map(|entry| match entry {
            Entry::Code(pair) => pair.left.or(pair.right),
            _ => None,
        }) else {
            return Position::BeforeFile;
        };
        let after = !matches!(entries[self.cursor], Entry::Code(_));
        let Some(expanded) = &self.expanded else {
            return Position::Line { row, after };
        };
        let header = expanded.rows[row].header();
        let Some(source) = expanded.rows.get(row + usize::from(header)) else {
            return Position::Path;
        };
        let saved = &self.files[self.file].rows;
        let mut previous = Position::Path;
        for pair in pairs(saved, self.layout == Layout::Paired) {
            for index in pair.sources() {
                let row = pair.left.unwrap_or(index);
                match compare(&saved[index], source) {
                    Some(std::cmp::Ordering::Equal) if !header => {
                        return Position::Line { row, after };
                    }
                    Some(std::cmp::Ordering::Less) => {
                        previous = Position::Line { row, after: true }
                    }
                    Some(_) => return previous,
                    None => {}
                }
            }
        }
        previous
    }
}

fn compare(saved: &Source, source: &Source) -> Option<std::cmp::Ordering> {
    let (a, b) = saved
        .left
        .zip(source.left)
        .or_else(|| saved.right.zip(source.right))?;
    Some(a.cmp(&b))
}
