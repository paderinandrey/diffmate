use crate::render::sanitize;
use crate::store::status::QueueRow;
use crate::tui::style::{Icon, Skin};
use ratatui::{
    text::{Line, Span},
    widgets::Cell,
};

fn badge(skin: Skin, value: &str, display: &str) -> Cell<'static> {
    let kind = value.split([' ', ':']).next().unwrap_or_default();
    let (glyph, style) = skin.status(kind);
    let symbol = if matches!(glyph, Icon::Running) {
        skin.spinner()
    } else {
        skin.symbol(glyph)
    };
    Cell::from(format!("{symbol} {}", sanitize(display))).style(style)
}

fn severity(skin: Skin, row: &QueueRow) -> Cell<'static> {
    if row.freshness.is_empty() {
        return Cell::from("-").style(skin.colors.muted);
    }
    if row.severity == [0; 3] {
        return Cell::from("No findings").style(skin.colors.green);
    }
    let mut spans = Vec::new();
    for ((name, suffix), n) in [("high", "H"), ("medium", "M"), ("low", "L")]
        .into_iter()
        .zip(row.severity)
    {
        if n > 0 {
            let (glyph, style) = skin.severity(name);
            spans.push(Span::styled(
                format!("{}{n}{suffix} ", skin.symbol(glyph)),
                style,
            ));
        }
    }
    Cell::from(Line::from(spans))
}

pub(super) fn cells(
    skin: Skin,
    row: &QueueRow,
    selected: bool,
    columns: &super::columns::Columns,
) -> Vec<Cell<'static>> {
    let p = skin.colors;
    let width = columns.width;
    let mark = if selected { "> " } else { "  " };
    let label = format!("{mark}{}", columns.label(&row.label));
    let mut cells = vec![Cell::from(label).style(if selected { p.blue.bold() } else { p.text })];
    if width < 38 {
        return cells;
    }
    let latest = if let Some(kind) = &row.activity {
        let (name, icon) = match kind.as_str() {
            "sync" => ("Syncing", Icon::Sync),
            "reconcile" => ("Reconciling", Icon::Sync),
            "publish" => ("Sending", Icon::Submitted),
            _ => ("Reviewing", Icon::Draft),
        };
        let glyph = if skin.animations {
            skin.spinner()
        } else {
            skin.symbol(icon)
        };
        Cell::from(format!("{glyph} {name}")).style(p.accent)
    } else {
        badge(skin, &row.latest, &columns.review(&row.latest))
    };
    cells.push(latest);
    if width >= 96 {
        cells.push(severity(skin, row));
    }
    if width >= 60 {
        let state = row.publication.split(':').next().unwrap_or_default();
        cells.push(badge(skin, state, state));
    }
    if width >= 120 {
        cells.push(Cell::from(sanitize(&row.tracking)).style(p.muted));
        cells.push(badge(
            skin,
            &row.freshness,
            &columns.freshness(&row.freshness),
        ));
    }
    cells
}
