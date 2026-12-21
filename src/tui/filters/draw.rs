use super::{DraftView, Menu, Threads};
use crate::{render::sanitize, tui::style::Skin};
use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Span},
    widgets::{Paragraph, Wrap},
};

impl Menu {
    pub fn draw(
        &self,
        frame: &mut Frame<'_>,
        area: Rect,
        skin: Skin,
        draft: &DraftView,
        threads: Option<&Threads>,
    ) {
        let p = skin.colors;
        let width = area.width.min(70);
        let height = area.height.min(15);
        let mut panel = Rect::new(
            area.x + (area.width - width) / 2,
            area.y + (area.height - height) / 2,
            width,
            height,
        );
        frame.render_widget(Paragraph::new("").style(p.panel), panel);
        let pad = u16::from(height >= 12);
        panel.y += pad;
        panel.height = panel.height.saturating_sub(pad);
        let mut lines = vec![Line::styled("  Review filters", p.accent.bold())];
        if height >= 11 {
            lines.push(Line::default());
        }
        let level = self.pending.severity.unwrap_or("all");
        let state = self.pending.status.label();
        let author = self
            .pending
            .author
            .as_deref()
            .map_or_else(|| "all".into(), |s| format!("@{}", sanitize(s)));
        for (i, (label, value)) in [
            ("AI severity", level),
            ("GH status", state),
            ("GH author", author.as_str()),
        ]
        .into_iter()
        .enumerate()
        {
            if height <= 3 && self.row != i {
                continue;
            }
            let chosen = self.row == i;
            let disabled = i > 0 && !self.has_snapshot;
            let value = if disabled { "unavailable" } else { value };
            let line = Line::from(vec![
                Span::raw(if chosen { " > " } else { "   " }),
                Span::raw(format!("{label:<14}")),
                Span::styled(
                    format!("< {value} >"),
                    if disabled { p.muted } else { p.teal.bold() },
                ),
            ]);
            lines.push(if chosen { line.style(p.focus) } else { line });
        }
        if height >= 10 {
            lines.push(Line::default());
        }
        let summary = self.pending.summary(draft, threads);
        lines.push(Line::styled(
            if summary.is_empty() {
                "  All findings and discussions".into()
            } else {
                format!("  {summary}")
            },
            p.accent,
        ));
        if height >= 12 {
            lines.push(Line::styled(
                "  Author means the first comment. Replies stay together.",
                p.muted,
            ));
            lines.push(Line::styled(
                "  Preview and send always use the full draft.",
                p.orange,
            ));
            lines.push(Line::default());
        }
        lines.push(Line::styled(
            "  Enter apply   Esc cancel   0 reset",
            p.text.bold(),
        ));
        lines.push(Line::styled("  Up/Down field   Left/Right value", p.muted));
        frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), panel);
    }
}
