use super::super::wrap;
use crate::render::sanitize;
use crate::store::status::DraftFinding;
use crate::tui::style::Skin;
use ratatui::text::{Line, Span};

pub(super) fn header(
    f: &DraftFinding,
    chosen: bool,
    width: usize,
    skin: Skin,
) -> Vec<Line<'static>> {
    let (level, severity) = skin.severity(&f.severity);
    let (symbol, decision) = skin.decision(&f.decision);
    let prefix = if chosen { "> " } else { "  " };
    let icon = |glyph| {
        if width >= 30 {
            format!("{} ", skin.symbol(glyph))
        } else {
            String::new()
        }
    };
    let anchor = if width >= 36
        && let Some(side) = &f.side
    {
        format!("{} {}", sanitize(&f.anchor()), sanitize(side))
    } else {
        sanitize(&f.anchor())
    };
    let p = skin.colors;
    let title = if f.decision == "dropped" {
        p.muted
    } else {
        ratatui::style::Style::new()
    };
    let gap = skin.separator();
    let mut spans = vec![
        Span::styled(
            format!("{prefix}{}[{}] ", icon(level), sanitize(&f.severity)),
            severity.bold(),
        ),
        Span::styled(sanitize(&f.title), title),
        Span::styled(format!("{gap}{anchor}{gap}"), p.muted),
        Span::styled(
            format!("{}{}", icon(symbol), sanitize(&f.decision)),
            decision,
        ),
    ];
    if let Some(hint) = &f.hint {
        spans.push(Span::styled(format!("  hint: {}", sanitize(hint)), p.muted));
    }
    let line = Line::from(spans);
    let text = line.to_string();
    if line.width() <= width && !text.contains('\n') {
        return vec![line];
    }
    wrap::lines(&text, width)
        .map(|s| Line::styled(s.to_owned(), severity))
        .collect()
}
