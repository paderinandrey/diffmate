use super::Offer;
use crate::{
    render::sanitize,
    tui::{confirm::Confirm, draw::wrap, style::Skin},
};
use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Span},
    widgets::Paragraph,
};

pub(in crate::tui) fn preview(
    frame: &mut Frame<'_>,
    area: Rect,
    skin: Skin,
    confirm: &Confirm,
    offer: &Offer,
) {
    offer.visible.set(area.width >= 24 && area.height >= 5);
    if !offer.visible.get() {
        frame.render_widget(
            Paragraph::new("Enlarge terminal to confirm. Esc cancels.").style(skin.colors.orange),
            area,
        );
        return;
    }
    let p = skin.colors;
    let text = sanitize(&confirm.prompt).replace('\t', "    ");
    let rows: Vec<_> = wrap::lines(&text, usize::from(area.width)).collect();
    let height = usize::from(area.height.saturating_sub(2));
    let at = offer.offset.get().min(rows.len().saturating_sub(height));
    offer.offset.set(at);
    let mut lines: Vec<_> = rows
        .iter()
        .skip(at)
        .take(height)
        .map(|&s| Line::raw(s))
        .collect();
    let safe = confirm.highlighted_safe;
    let option = |s: &str, active: bool| {
        if active {
            format!("[{s}]")
        } else {
            s.to_owned()
        }
    };
    lines.push(Line::from(vec![
        Span::styled(
            option(&confirm.safe, safe),
            if safe { p.teal.reversed() } else { p.teal },
        ),
        Span::raw("    "),
        Span::styled(
            option(&confirm.danger, !safe),
            if safe { p.orange } else { p.orange.reversed() },
        ),
    ]));
    let pos = if rows.len() > height {
        format!(
            "{} / {}   Up/Down scroll   ",
            (at + height).min(rows.len()),
            rows.len()
        )
    } else {
        String::new()
    };
    lines.push(Line::styled(
        format!("{pos}Left/Right choose   Enter confirm   Esc cancel"),
        p.muted,
    ));
    frame.render_widget(Paragraph::new(lines).style(p.panel), area);
}
