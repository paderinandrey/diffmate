mod build;
mod draw;
mod keys;
mod row;
mod summary;

use super::{Entry, Note, Viewer};
use crate::store::status::DraftView;
use ratatui::crossterm::event::KeyCode;

#[derive(Clone, Copy, Default)]
struct Counts {
    ai: usize,
    open: usize,
    files: usize,
}

struct Row {
    label: String,
    file: Option<usize>,
    parent: Option<usize>,
    depth: usize,
    folded: bool,
    counts: Counts,
}

pub(super) struct Tree {
    rows: Vec<Row>,
    visible: Vec<usize>,
    cursor: usize,
    height: usize,
    outside: usize,
}

impl Tree {
    pub(super) fn search_file(&self) -> Option<usize> {
        self.rows[self.visible[self.cursor]..]
            .iter()
            .find_map(|row| row.file)
    }
}

impl Viewer {
    pub(super) fn recount(&mut self, draft: &DraftView) {
        if self.tree.is_some() {
            let fresh = Tree::build(self, draft);
            if let Some(tree) = &mut self.tree {
                tree.outside = fresh.outside;
                for (row, updated) in tree.rows.iter_mut().zip(fresh.rows) {
                    row.counts = updated.counts;
                }
            }
        }
    }

    pub(in crate::tui) fn selected_file(&self) -> Option<usize> {
        if let Some(tree) = &self.tree {
            return tree.rows[tree.visible[tree.cursor]].file;
        }
        (self.active && !self.files[self.file].name.is_empty()).then_some(self.file)
    }

    pub fn in_tree(&self) -> bool {
        self.tree.is_some()
    }

    pub fn tree_key(&mut self, key: KeyCode, draft: &DraftView) -> Result<(), &'static str> {
        if self.files.len() == 1 && self.files[0].name.is_empty() {
            return Err("No files in the saved patch.");
        }
        let Some(tree) = &mut self.tree else {
            self.tree = Some(Tree::build(self, draft));
            return Ok(());
        };
        if matches!(
            key,
            KeyCode::Esc | KeyCode::Char('f') | KeyCode::Tab | KeyCode::BackTab
        ) {
            self.tree = None;
        } else if let Some(index) = tree.navigate(key) {
            self.tree = None;
            if index != self.file {
                self.file = index;
                self.expanded = None;
            }
            self.rebuild(draft);
            let undecided = self.entries.iter().position(|row| {
                matches!(row, Entry::Inline(Note::Agent(i)) if draft.findings[*i].decision == "undecided")
            });
            let open = self.entries.iter().position(|row| match row {
                Entry::Inline(Note::Thread(i)) | Entry::Detached(i) => {
                    self.threads.as_ref().is_some_and(|d| {
                        self.filters.target(&d.items[*i])
                            && d.items[*i].path.as_ref() == Some(&self.current().name)
                    })
                }
                _ => false,
            });
            let first = self
                .entries
                .iter()
                .position(|row| matches!(row, Entry::Inline(_)));
            self.select(undecided.or(open).or(first).unwrap_or(0));
        }
        Ok(())
    }
}
