mod cells;
mod columns;

use super::{Session, bottom};
use crate::render::sanitize;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Stylize;
use ratatui::widgets::{Paragraph, Row, Table};

pub(super) fn screen(frame: &mut Frame<'_>, session: &Session, mut area: Rect) {
    let skin = session.skin;
    let p = skin.colors;
    if session.rows.is_empty() {
        let text = if area.height >= 4 {
            "No targets.\n\nRun diffmate watch to discover review requests\nor diffmate review <pr-url> to review one PR."
        } else {
            "No targets."
        };
        frame.render_widget(Paragraph::new(text).style(p.muted).centered(), area);
        return;
    }
    let width = area.width;
    if width < 120
        && area.height >= 4
        && let Some(pr) = session.rows.get(session.selected)
    {
        let detail = format!(
            "{}  {}  {}",
            sanitize(&pr.label),
            sanitize(&pr.tracking),
            sanitize(&pr.freshness)
        );
        let detail = if width < 60 {
            format!(
                "{}  {}\n{detail}",
                sanitize(&pr.latest),
                sanitize(&pr.publication)
            )
        } else {
            detail
        };
        bottom(frame, &mut area, &detail, p.muted);
    }
    let header = area.height >= 7;
    let columns = columns::Columns::new(width);
    let room = usize::from(area.height).saturating_sub(usize::from(header));
    let start = (session.selected + 1).saturating_sub(room);
    let rows = session
        .rows
        .iter()
        .enumerate()
        .skip(start)
        .take(room)
        .map(|(index, row)| {
            let selected = index == session.selected;
            let row = Row::new(cells::cells(skin, row, selected, &columns));
            if selected { row.style(p.focus) } else { row }
        });
    let mut table = Table::new(rows, columns.sizes.iter().map(|(_, w)| *w)).column_spacing(1);
    if header {
        table = table.header(
            Row::new(columns.sizes.iter().map(|(title, _)| *title))
                .style(p.panel.patch(p.muted))
                .bold(),
        );
    }
    frame.render_widget(table, area);
}
