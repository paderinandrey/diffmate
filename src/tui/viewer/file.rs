use super::highlight::{self, Syntax};
use crate::diff;
use crate::render::sanitize;
use ratatui::text::Line;

pub(super) struct Source {
    pub left: Option<u32>,
    pub right: Option<u32>,
    pub code: Line<'static>,
    pub no_newline: bool,
}

impl Source {
    pub fn removed(&self) -> bool {
        self.left.is_some() && self.right.is_none()
    }
    pub fn added(&self) -> bool {
        self.left.is_none() && self.right.is_some()
    }
    pub fn header(&self) -> bool {
        self.left.is_none() && self.right.is_none()
    }
}

pub(super) struct File {
    pub name: String,
    pub old: Option<String>,
    pub new: Option<String>,
    pub rows: Vec<Source>,
}

impl File {
    pub fn parse(file: diff::File<'_>, syntax: Option<&Syntax>, budget: &mut usize) -> Self {
        let name = file.path().unwrap_or(file.label).to_owned();
        let mut rows = Vec::new();
        for h in file.hunks {
            rows.push(Source {
                left: None,
                right: None,
                code: Line::raw(sanitize(h.label)),
                no_newline: false,
            });
            let mut left = syntax.and_then(|s| s.painter(file.old.as_deref().unwrap_or(&name)));
            let mut right = syntax.and_then(|s| s.painter(&name));
            for row in h.lines {
                let before = row
                    .old
                    .map(|_| highlight::line(row.text, &mut left, budget));
                let code = if row.new.is_some() {
                    highlight::line(row.text, &mut right, budget)
                } else {
                    before.unwrap_or_default()
                };
                rows.push(Source {
                    left: row.old,
                    right: row.new,
                    code,
                    no_newline: row.no_newline,
                });
            }
        }
        Self {
            name,
            old: file.old,
            new: file.new,
            rows,
        }
    }

    pub fn label(&self) -> String {
        match (&self.old, &self.new) {
            (Some(a), Some(b)) if a != b => format!("{} -> {}", sanitize(a), sanitize(b)),
            _ if self.name.is_empty() => "No text changes".into(),
            _ => sanitize(&self.name),
        }
    }
}
