use super::{Panel, Skin};
use crate::error::Error;
use crate::publish::{Preview, preview};
use crate::render::sanitize;
use crate::store::status::DraftView;

impl Panel {
    pub(in crate::tui) fn preview(skin: Skin, draft: &DraftView) -> Result<Self, Error> {
        let Preview {
            body,
            comments,
            general,
        } = preview(draft)?;
        let p = skin.colors;
        let mut lines = Vec::new();
        let count = |state: &str| {
            draft
                .findings
                .iter()
                .filter(|f| f.decision == state)
                .count()
        };
        let undecided = count("undecided");
        if undecided > 0 {
            lines.push((
                p.orange.bold(),
                format!("Partial preview. {undecided} undecided and excluded."),
            ));
        }
        let limit = if draft.included && draft.limitation.is_some() {
            "included"
        } else {
            "excluded"
        };
        lines.push((
            p.teal,
            format!(
                "{} inline   {general} general   {} dropped",
                comments.len(),
                count("dropped")
            ),
        ));
        lines.push((
            p.muted,
            format!(
                "Limitation {limit}   Future improvements {}",
                draft.future.len()
            ),
        ));
        lines.push((p.accent.bold(), "\nReview body".into()));
        lines.push(if body.is_empty() {
            (p.muted, "No visible body text.".into())
        } else {
            (p.text, sanitize(&body))
        });
        if !comments.is_empty() {
            lines.push((p.accent.bold(), "\nInline comments".into()));
        }
        for comment in comments {
            lines.push((
                p.blue.bold(),
                format!(
                    "\n{}:{}  {}",
                    sanitize(&comment.path),
                    comment.line,
                    sanitize(&comment.side)
                ),
            ));
            lines.push((p.text, sanitize(&comment.body)));
        }
        Ok(Self {
            kind: super::Kind::Preview,
            lines,
            offset: 0,
        })
    }
}
