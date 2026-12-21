mod args;
mod editor;
mod expand;
use super::{Entry, File, Note, Viewer, highlight::Syntax};
use crate::{paths::Paths, store::status::DraftView};
pub(in crate::tui) use editor::open;
use std::path::PathBuf;

pub(in crate::tui) struct Location {
    pub repo: PathBuf,
    pub sha: String,
    pub path: String,
    pub line: u32,
}

pub(in crate::tui) fn valid(sha: &str) -> bool {
    matches!(sha.len(), 40 | 64) && sha.bytes().all(|c| c.is_ascii_hexdigit())
}

impl Viewer {
    pub fn location(&self, draft: &DraftView, paths: &Paths) -> Option<Location> {
        let file = self.current();
        let (left, line) = match self.entries[self.cursor] {
            Entry::Code(pair) => {
                let row = &file.rows[pair.right.or(pair.left)?];
                (row.right.is_none(), row.right.or(row.left)?)
            }
            Entry::Inline(Note::Agent(n)) => {
                let f = &draft.findings[n];
                (
                    f.side.as_deref() == Some("LEFT"),
                    u32::try_from(f.line?).ok()?,
                )
            }
            Entry::Inline(Note::Thread(n)) => {
                let t = &self.threads.as_ref()?.items[n];
                (t.side.as_deref() == Some("LEFT"), t.line?)
            }
            _ => return None,
        };
        let (sha, path) = if left {
            (&self.base, file.old.as_ref()?)
        } else {
            (&self.head, file.new.as_ref()?)
        };
        if !valid(sha) {
            return None;
        }
        Some(Location {
            repo: paths.repo_dir(&self.pr.owner, &self.pr.repo),
            sha: sha.clone(),
            path: path.clone(),
            line,
        })
    }
}
