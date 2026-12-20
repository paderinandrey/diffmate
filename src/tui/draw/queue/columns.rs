use crate::render::sanitize;
use ratatui::layout::Constraint::{self, Length};

pub(super) struct Columns {
    pub sizes: Vec<(&'static str, Constraint)>,
    pub label: usize,
    pub compact: bool,
    pub width: u16,
}

impl Columns {
    pub fn new(width: u16) -> Self {
        let compact = width < 78 || (120..148).contains(&width);
        let mut sizes = vec![("  Pull request", Length(0))];
        if width >= 38 {
            sizes.push(("Latest review", Length(if compact { 16 } else { 28 })));
        }
        if width >= 96 {
            sizes.push(("Draft H/M/L", Length(16)));
        }
        if width >= 60 {
            sizes.push(("Publication", Length(13)));
        }
        if width >= 120 {
            sizes.extend([
                ("Tracking", Length(10)),
                ("Draft freshness", Length(if compact { 32 } else { 48 })),
            ]);
        }
        let mut remaining = width;
        for (_, size) in sizes.iter().skip(1) {
            if let Length(w) = size {
                remaining = remaining.saturating_sub(*w + 1);
            }
        }
        sizes[0].1 = Length(remaining);
        Self {
            sizes,
            label: usize::from(remaining.saturating_sub(2)),
            compact,
            width,
        }
    }

    pub fn label(&self, label: &str) -> String {
        let clean = sanitize(label);
        if clean.len() <= self.label {
            return clean;
        }
        let Some((name, number)) = clean.rsplit_once('#') else {
            return clean;
        };
        let suffix = format!("..#{number}");
        let keep = self.label.saturating_sub(suffix.len());
        if keep == 0 {
            return format!("#{number}");
        }
        format!("{}{suffix}", name.chars().take(keep).collect::<String>())
    }

    pub fn review(&self, status: &str) -> String {
        if !self.compact {
            return status.to_owned();
        }
        match status {
            value if value.starts_with("succeeded") => "Reviewed".into(),
            value if value.starts_with("failed") => "Failed".into(),
            _ => status.into(),
        }
    }

    pub fn freshness(&self, value: &str) -> String {
        if !self.compact {
            return value.to_owned();
        }
        value
            .replace(": head ", " ")
            .replace(", checked ", "  ")
            .replace("just now", "now")
    }
}
