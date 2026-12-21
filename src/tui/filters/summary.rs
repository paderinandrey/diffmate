use super::{DraftView, Filters, Threads};
use crate::render::sanitize;

impl Filters {
    pub fn summary(&self, draft: &DraftView, threads: Option<&Threads>) -> String {
        let mut parts = Vec::new();
        if let Some(level) = self.severity {
            let count = draft
                .findings
                .iter()
                .filter(|f| self.ai(&f.severity))
                .count();
            parts.push(format!("AI {level} {count}/{}", draft.findings.len()));
        }
        if self.github() {
            let count = threads.map_or_else(
                || "unavailable".into(),
                |set| {
                    let n = set.items.iter().filter(|t| self.thread(t)).count();
                    format!("{n}/{}", set.items.len())
                },
            );
            let who = self
                .author
                .as_deref()
                .map_or_else(String::new, |a| format!(" @{}", sanitize(a)));
            parts.push(format!("GH {}{who} {count}", self.status.label()));
        }
        parts.join("   ")
    }
}
