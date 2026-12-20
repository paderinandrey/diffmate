use super::super::{Entry, Note, Viewer};
use crate::render::sanitize;
use crate::store::status::DraftView;
use crate::tui::{draw::wrap, style::Skin};
use ratatui::{style::Style, text::Line};

impl Viewer {
    pub(super) fn notes(
        &self,
        entry: Entry,
        draft: &DraftView,
        width: u16,
        skin: Skin,
        selected: bool,
    ) -> Vec<Line<'static>> {
        let p = skin.colors;
        let note = match entry {
            Entry::Inline(note) => note,
            Entry::Detached(i) => Note::Thread(i),
            _ => return vec![],
        };
        let closed = self.collapsed.contains(&note);
        let pointer = if selected { ">" } else { " " };
        let plain = skin.icons == crate::config::Icons::Ascii;
        let fold = if closed {
            if plain { "+" } else { "▸" }
        } else if plain {
            "-"
        } else {
            "▾"
        };
        let rail = if plain { "|" } else { "│" };
        let mut result = Vec::new();
        let mut push = |text: String, style: Style| {
            let w = usize::from(width).saturating_sub(4).max(1);
            for part in wrap::lines(&sanitize(&text), w) {
                let line = format!("{pointer} {rail} {part}");
                let style = if selected {
                    style.patch(p.focus)
                } else {
                    style
                };
                result.push(Line::styled(line, style));
            }
        };
        match note {
            Note::Agent(i) => {
                let f = &draft.findings[i];
                let (glyph, color) = skin.severity(&f.severity);
                let (action, _) = skin.decision(&f.decision);
                let side = f.side.as_deref().unwrap_or_default();
                push(
                    format!(
                        "{fold} AI {side}  {} {}  {} {}  {}",
                        skin.symbol(glyph),
                        f.severity,
                        skin.symbol(action),
                        f.decision,
                        f.title
                    ),
                    color.bold(),
                );
                if !closed {
                    push(f.body.clone(), p.muted);
                }
            }
            Note::Thread(i) => {
                let Some(t) = self.threads.as_ref().and_then(|s| s.items.get(i)) else {
                    return result;
                };
                let status = if t.resolved { "Resolved" } else { "Unresolved" };
                let side = t.side.as_deref().unwrap_or("?");
                let label = if matches!(entry, Entry::Detached(_)) {
                    let reason = if t.outdated { "outdated" } else { "unplaced" };
                    format!(
                        " [{reason}] {}:{}",
                        t.path.as_deref().unwrap_or("?"),
                        t.line.map_or("?".into(), |n| n.to_string())
                    )
                } else {
                    String::new()
                };
                push(
                    format!("{fold} GitHub {side}  {status}{label}"),
                    if t.resolved { p.green } else { p.orange },
                );
                if !closed {
                    for comment in &t.comments {
                        push(
                            format!("@{}  {}", comment.author, comment.created_at),
                            p.blue,
                        );
                        push(comment.body.clone(), p.muted);
                    }
                }
            }
        }
        result
    }
}
