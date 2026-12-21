use super::{Counts, DraftView, Row, Tree, Viewer};
use crate::render::sanitize;
use std::collections::HashMap;

impl Tree {
    pub(super) fn build(view: &Viewer, draft: &DraftView) -> Self {
        let mut counts: HashMap<&str, Counts> = HashMap::new();
        for finding in &draft.findings {
            if let Some(path) = finding.path.as_deref()
                && view.filters.ai(&finding.severity)
                && finding.line.is_some()
                && finding.side.is_some()
            {
                counts.entry(path).or_default().ai += 1;
            }
        }
        let mut outside = 0;
        for t in view
            .threads
            .iter()
            .flat_map(|d| &d.items)
            .filter(|t| view.filters.target(t))
        {
            if let Some(path) = t.path.as_deref() {
                counts.entry(path).or_default().open += 1;
            } else {
                outside += 1;
            }
        }
        let mut paths: Vec<_> = view
            .files
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let parts = if f.old.is_none() && f.new.is_none() {
                    vec![f.name.as_str()]
                } else {
                    f.name.split('/').collect()
                };
                (parts, i)
            })
            .collect();
        paths.sort_unstable();
        let mut rows: Vec<Row> = Vec::new();
        let mut dirs: Vec<(&str, usize)> = Vec::new();
        let mut cursor = 0;
        for (mut parts, i) in paths {
            let label = sanitize(parts.pop().unwrap_or_default());
            let mut count = counts
                .remove(view.files[i].name.as_str())
                .unwrap_or_default();
            count.files = 1;
            let common = dirs
                .iter()
                .zip(&parts)
                .take_while(|((a, _), b)| a == *b)
                .count();
            dirs.truncate(common);
            for part in parts.into_iter().skip(common) {
                rows.push(Row {
                    label: format!("{}/", sanitize(part)),
                    file: None,
                    parent: dirs.last().map(|d| d.1),
                    depth: dirs.len(),
                    folded: false,
                    counts: Counts::default(),
                });
                dirs.push((part, rows.len() - 1));
            }
            for &(_, dir) in &dirs {
                let sum = &mut rows[dir].counts;
                sum.ai += count.ai;
                sum.open += count.open;
                sum.files += 1;
            }
            if i == view.file {
                cursor = rows.len();
            }
            rows.push(Row {
                label,
                file: Some(i),
                parent: dirs.last().map(|d| d.1),
                depth: dirs.len(),
                folded: false,
                counts: count,
            });
        }
        Self {
            visible: (0..rows.len()).collect(),
            rows,
            cursor,
            height: 1,
            outside: outside + counts.values().map(|c| c.open).sum::<usize>(),
        }
    }
}
