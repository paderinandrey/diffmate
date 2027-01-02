mod patch;

use super::{Kind, Panel, Skin};
use crate::{
    render::sanitize,
    store::{comparison::Comparison, status::DraftView},
};
use patch::Patch;
use ratatui::crossterm::event::KeyCode;

pub(super) struct Changes {
    pub head: String,
    pub base: String,
    pub patch: Patch,
    pub code: bool,
}

impl Panel {
    pub(in crate::tui) fn comparison(
        skin: Skin,
        draft: &DraftView,
        review: &Comparison,
        patch: Result<Vec<u8>, String>,
    ) -> Self {
        let p = skin.colors;
        let mut lines = Vec::new();
        let head = sanitize(&draft.head);
        let previous = sanitize(&review.previous);
        let base = sanitize(review.code_base.as_deref().unwrap_or(&review.previous));
        lines.push((p.muted, format!("Findings  {previous:.12} -> {head:.12}")));
        if let Some(note) = &draft.limitation {
            lines.push((p.orange, format!("Review limit: {}", sanitize(note))));
        }
        for (name, linked, style) in [("New", false, p.blue), ("Remaining", true, p.orange)] {
            let items = draft.findings.iter().filter(|f| f.hint.is_some() == linked);
            lines.push((style.bold(), format!("{name} ({})", items.clone().count())));
            for f in items {
                let mut line = format!("  {}  {}", f.anchor(), f.title);
                if let Some(hint) = &f.hint {
                    line.push_str("  hint: ");
                    line.push_str(hint);
                }
                lines.push((p.text, sanitize(&line)));
            }
        }
        for (name, fixed, style) in [
            ("Fixed (agent assessment)", true, p.green),
            ("Uncertain", false, p.yellow),
        ] {
            let items = review
                .missing
                .iter()
                .filter(|f| f.evidence.is_some() == fixed);
            lines.push((style.bold(), format!("{name} ({})", items.clone().count())));
            for f in items {
                let file = f.path.as_deref().unwrap_or("(no file)");
                lines.push((
                    p.text,
                    sanitize(&format!("  {file}  {}  [{}]", f.title, f.decision)),
                ));
                if let Some(evidence) = &f.evidence {
                    lines.push((p.muted, sanitize(&format!("    {evidence}"))));
                }
            }
        }
        let patch = Patch::new(patch);
        lines.push((
            p.teal,
            format!(
                "Tab  Code  {base:.12} -> {head:.12}  /  {}",
                patch.summary()
            ),
        ));
        Self {
            kind: Kind::Comparison(Box::new(Changes {
                head,
                base,
                patch,
                code: false,
            })),
            lines,
            offset: 0,
        }
    }

    pub(in crate::tui) fn is_comparison(&self) -> bool {
        matches!(self.kind, Kind::Comparison(_))
    }
}

impl Changes {
    pub(super) fn handle(&mut self, key: KeyCode, height: usize) -> bool {
        if matches!(key, KeyCode::Tab | KeyCode::BackTab) {
            self.code = !self.code;
            true
        } else if self.code {
            self.patch.navigate(key, height);
            true
        } else {
            false
        }
    }
}
