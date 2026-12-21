use super::Viewer;
use crate::{render::sanitize, store::status::DraftView, tui::style::Skin};
use ratatui::{
    Frame,
    layout::Rect,
    text::Line,
    widgets::{Paragraph, Wrap},
};

pub(super) fn draw(
    frame: &mut Frame<'_>,
    area: Rect,
    view: &Viewer,
    draft: &DraftView,
    index: usize,
    skin: Skin,
) {
    let Some(tree) = &view.tree else { return };
    let row = &tree.rows[index];
    let p = skin.colors;
    let mut lines = vec![Line::styled(" Review overview", p.accent.bold())];
    lines.push(Line::styled(
        format!(" {}", view.thread_status(false)),
        p.muted,
    ));
    if tree.outside > 0 {
        let kind = if view.filters.github() {
            "matching"
        } else {
            "open"
        };
        let text = format!(
            " {} {kind} outside patch / Esc then t to navigate",
            tree.outside
        );
        lines.push(Line::styled(text, p.orange));
    }
    lines.push(Line::default());
    if let Some(i) = row.file {
        let file = &view.files[i];
        lines.push(Line::styled(file.label(), p.blue.bold()));
        for f in draft
            .findings
            .iter()
            .filter(|f| view.filters.ai(&f.severity) && f.path.as_ref() == Some(&file.name))
        {
            if let (Some(side), Some(line)) = (&f.side, f.line) {
                let (_, color) = skin.severity(&f.severity);
                lines.push(Line::styled(
                    sanitize(&format!("AI {side} {line}  {}  {}", f.severity, f.decision)),
                    color,
                ));
                lines.push(Line::styled(sanitize(&f.title), p.text));
            }
        }
        for t in view
            .threads
            .iter()
            .flat_map(|d| &d.items)
            .filter(|t| view.filters.target(t) && t.path.as_ref() == Some(&file.name))
        {
            let state = if t.outdated {
                "outdated"
            } else if t.resolved {
                "resolved"
            } else {
                "open"
            };
            let author = t.comments.first().map_or("unknown", |c| &c.author);
            lines.push(Line::styled(
                format!("GitHub {state}  @{}", sanitize(author)),
                p.orange,
            ));
            if let Some(comment) = t.comments.first() {
                lines.push(Line::styled(
                    sanitize(comment.body.lines().next().unwrap_or("")),
                    p.text,
                ));
            }
        }
        if row.counts.ai == 0 && row.counts.open == 0 {
            lines.push(Line::styled("No notes to display for this file.", p.muted));
        }
    } else {
        lines.push(Line::styled(row.label.clone(), p.blue.bold()));
        lines.push(Line::styled(
            format!("{} files in this folder", row.counts.files),
            p.text,
        ));
        lines.push(Line::styled("Enter to fold or expand", p.muted));
    }
    frame.render_widget(
        Paragraph::new(lines)
            .style(p.panel)
            .wrap(Wrap { trim: false }),
        area,
    );
}
