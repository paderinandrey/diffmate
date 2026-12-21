mod hunk;
mod path;
#[cfg(test)]
mod tests;

use crate::agent::Side;
pub(crate) use hunk::Code;
use std::collections::{HashMap, HashSet};

#[derive(Default)]
struct Lines {
    left: HashSet<u32>,
    right: HashSet<u32>,
}

#[derive(Default)]
pub(crate) struct DiffIndex {
    files: HashMap<String, Lines>,
}

impl DiffIndex {
    pub fn contains(&self, path: &str, side: Side, line: u32) -> bool {
        self.files.get(path).is_some_and(|lines| match side {
            Side::Left => lines.left.contains(&line),
            Side::Right => lines.right.contains(&line),
        })
    }
}

pub(crate) struct File<'a> {
    pub old: Option<String>,
    pub new: Option<String>,
    pub label: &'a str,
    pub hunks: Vec<Hunk<'a>>,
}

pub(crate) struct Hunk<'a> {
    pub label: &'a str,
    pub lines: Vec<Code<'a>>,
}

impl File<'_> {
    pub fn path(&self) -> Option<&str> {
        self.new.as_deref().or(self.old.as_deref())
    }
}

pub(crate) fn files(text: &str) -> Vec<File<'_>> {
    let mut lines = text.lines().peekable();
    let mut files = Vec::new();
    while let Some(line) = lines.next() {
        if let Some(label) = line.strip_prefix("diff --git ") {
            files.push(File {
                old: None,
                new: None,
                label,
                hunks: Vec::new(),
            });
        } else if let Some(file) = files.last_mut() {
            if let Some(rest) = line.strip_prefix("--- ") {
                file.old = path::target(rest, 'a');
            } else if let Some(rest) = line.strip_prefix("+++ ") {
                file.new = path::target(rest, 'b');
            } else if let Some(name) = line
                .strip_prefix("rename from ")
                .or_else(|| line.strip_prefix("copy from "))
            {
                file.old = Some(path::metadata(name));
            } else if let Some(name) = line
                .strip_prefix("rename to ")
                .or_else(|| line.strip_prefix("copy to "))
            {
                file.new = Some(path::metadata(name));
            } else if let Some(header) = hunk::header(line) {
                let mut rows = Vec::new();
                hunk::consume(&header, &mut lines, |code| rows.push(code));
                file.hunks.push(Hunk {
                    label: line,
                    lines: rows,
                });
            }
        }
    }
    for file in &mut files {
        if file.hunks.is_empty()
            && file.path().is_none()
            && let Some(name) = path::unchanged_path(file.label)
        {
            file.old = Some(name.clone());
            file.new = Some(name);
        }
    }
    files
}

pub(crate) fn parse(diff: &[u8]) -> DiffIndex {
    let text = String::from_utf8_lossy(diff);
    let mut index = DiffIndex::default();
    for file in files(&text) {
        let Some(key) = file.path().filter(|_| !file.hunks.is_empty()) else {
            continue;
        };
        let entry = index.files.entry(key.to_owned()).or_default();
        for row in file.hunks.into_iter().flat_map(|h| h.lines) {
            entry.left.extend(row.old);
            entry.right.extend(row.new);
        }
    }
    index
}
