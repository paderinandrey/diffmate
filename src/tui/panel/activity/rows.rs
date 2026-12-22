use crate::render::sanitize;
use crate::store::activity::{Event, Kind};
use crate::tui::{
    draw::wrap,
    style::{Icon, Skin},
};
use ratatui::{
    style::Style,
    text::{Line, Span},
};

fn badge(kind: Kind, skin: Skin) -> (Icon, Style, &'static str) {
    let p = skin.colors;
    match kind {
        Kind::Own => (Icon::Repo, p.blue, "Authored"),
        Kind::Requested => (Icon::Watch, p.blue, "Requested"),
        Kind::Queued => (Icon::Queued, p.yellow, "Queued"),
        Kind::Held => (Icon::Queued, p.yellow, "On hold"),
        Kind::Preparing => (Icon::Running, p.accent, "Preparing"),
        Kind::Started => (Icon::Running, p.accent, "Review started"),
        Kind::Ready => (Icon::Ready, p.green, "Draft ready"),
        Kind::Reused => (Icon::Draft, p.teal, "Draft reused"),
        Kind::Retry => (Icon::Sync, p.orange, "Retry queued"),
        Kind::Failed => (Icon::Failed, p.red, "Failed"),
        Kind::Cancelled => (Icon::Dropped, p.muted, "Cancelled"),
    }
}

pub(super) fn time(at: i64) -> String {
    crate::watch::utc(at)
        .trim_end_matches('Z')
        .replace('T', " ")
}

fn clean(text: &str) -> String {
    sanitize(text).replace(['\n', '\r', '\t'], " ")
}

pub(super) fn event(event: &Event, skin: Skin, width: usize) -> Vec<Line<'static>> {
    let p = skin.colors;
    let (icon, color, stage) = badge(event.kind, skin);
    let at = time(event.at);
    let status = format!(" {} {stage:<14} ", skin.symbol(icon));
    let label = clean(&event.label);
    let mut lines = Vec::new();
    let heading = Line::from(vec![
        Span::styled(format!(" {at} "), p.muted),
        Span::styled(status, color.bold()),
        Span::styled(format!(" {label}"), p.text.bold()),
    ]);
    if heading.width() <= width {
        lines.push(heading);
    } else {
        for text in [
            format!(" {} {stage}", skin.symbol(icon)),
            format!(" {label}"),
            format!(" {at}"),
        ] {
            let style = if lines.is_empty() {
                color.bold()
            } else {
                p.text
            };
            lines.extend(wrap::lines(&text, width).map(|s| Line::styled(s.to_owned(), style)));
        }
    }
    let parts = [
        Some(event.detail.as_str()),
        event.reviewer.as_deref(),
        event.origin.as_deref(),
    ];
    let detail = parts
        .into_iter()
        .flatten()
        .filter(|s| !s.is_empty())
        .map(clean)
        .collect::<Vec<_>>()
        .join(skin.separator());
    let prefix = if width >= 84 {
        "                      "
    } else if width >= 24 {
        "   "
    } else {
        ""
    };
    if !detail.is_empty() {
        for part in wrap::lines(&detail, width.saturating_sub(prefix.len())) {
            lines.push(Line::styled(format!("{prefix}{part}"), p.muted));
        }
    }
    lines
}
