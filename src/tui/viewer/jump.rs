use super::{Entry, Note, Viewer};
use crate::store::status::DraftView;
use std::{collections::HashSet, ops::Range};

impl Viewer {
    fn find(
        &self,
        rows: &[Entry],
        mut span: Range<usize>,
        github: bool,
        reverse: bool,
    ) -> Option<usize> {
        let eligible = |&i: &usize| match rows[i] {
            Entry::Inline(Note::Agent(_)) => !github,
            Entry::Inline(Note::Thread(n)) | Entry::Detached(n) => {
                github
                    && self
                        .threads
                        .as_ref()
                        .is_some_and(|t| self.filters.target(&t.items[n]))
            }
            _ => false,
        };
        if reverse {
            span.rev().find(eligible)
        } else {
            span.find(eligible)
        }
    }

    pub fn jump(&mut self, draft: &DraftView, key: char) -> Result<(), &'static str> {
        let github = matches!(key, 't' | 'T');
        let reverse = matches!(key, 'T' | '{');
        if github {
            let threads = self.threads.as_ref().ok_or("GitHub threads unavailable.")?;
            if !threads.items.iter().any(|t| self.filters.target(t)) {
                if self.filters.github() {
                    return Err("No matching GitHub threads. Press 0 to reset.");
                }
                return Err("No open GitHub threads in this snapshot.");
            }
            if !self.show_threads {
                self.show_threads = true;
                self.reflow(draft);
            }
        }
        let len = self.entries.len();
        let first = if reverse {
            0..self.cursor
        } else {
            self.cursor + 1..len
        };
        if let Some(at) = self.find(&self.entries, first, github, reverse) {
            self.select(at);
            return Ok(());
        }
        let paths: HashSet<_> = if github {
            self.threads
                .iter()
                .flat_map(|d| &d.items)
                .filter(|t| self.filters.target(t))
                .filter_map(|t| t.path.as_deref())
                .collect()
        } else {
            draft
                .findings
                .iter()
                .filter(|f| f.line.is_some() && self.filters.ai(&f.severity))
                .filter_map(|f| f.path.as_deref())
                .collect()
        };
        let n = self.files.len();
        for step in 1..n {
            let i = (self.file + if reverse { n - step } else { step }) % n;
            if !(paths.contains(self.files[i].name.as_str()) || github && i == 0) {
                continue;
            }
            let rows = self.entries_for(i, draft);
            if let Some(at) = self.find(&rows, 0..rows.len(), github, reverse) {
                self.file = i;
                self.entries = rows;
                self.expanded = None;
                self.select(at);
                return Ok(());
            }
        }
        let rest = if reverse {
            self.cursor..len
        } else {
            0..self.cursor + 1
        };
        let at = self
            .find(&self.entries, rest, github, reverse)
            .ok_or("No inline AI findings.")?;
        self.select(at);
        Ok(())
    }
}
