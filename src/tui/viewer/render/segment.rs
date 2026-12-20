use super::super::{Viewer, file::Source};
use crate::tui::style::Skin;
use ratatui::{Frame, layout::Rect, widgets::Paragraph};
impl Viewer {
    pub(super) fn segment(
        &self,
        frame: &mut Frame<'_>,
        area: Rect,
        line: &Source,
        gutter: &str,
        selected: bool,
        skin: Skin,
    ) {
        let p = skin.colors;
        let (sign, color) = if line.added() {
            ("+", p.green)
        } else if line.removed() {
            ("-", p.red)
        } else {
            (" ", p.muted)
        };
        let focus = if selected {
            p.focus
        } else {
            ratatui::style::Style::default()
        };
        let pointer = if selected { ">" } else { " " };
        let prefix = format!("{pointer}{gutter} {sign} ");
        let size = u16::try_from(prefix.len())
            .unwrap_or(area.width)
            .min(area.width);
        frame.render_widget(
            Paragraph::new(prefix).style(color.patch(focus)),
            Rect {
                width: size,
                ..area
            },
        );
        let source = Rect {
            x: area.x + size,
            width: area.width - size,
            ..area
        };
        let off = u16::try_from(self.horizontal).unwrap_or(u16::MAX);
        let style = if sign == " " {
            focus
        } else {
            color.patch(focus)
        };
        frame.render_widget(
            Paragraph::new(line.code.clone())
                .style(style)
                .scroll((0, off)),
            source,
        );
    }
}
