use super::super::{Viewer, file::Source};
use crate::tui::style::Skin;
use ratatui::{Frame, layout::Rect, style::Style, text::Line, widgets::Paragraph};
use unicode_width::UnicodeWidthStr;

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
        let focus = if selected { p.focus } else { Style::default() };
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
        let style = if sign == " " {
            focus
        } else {
            color.patch(focus)
        };
        self.source_line(frame, source, &line.code, style);
    }

    pub(super) fn source_line(
        &self,
        frame: &mut Frame<'_>,
        area: Rect,
        line: &Line<'_>,
        style: Style,
    ) {
        let buffer = frame.buffer_mut();
        buffer.set_style(area, style);
        if self.horizontal == 0 {
            frame.render_widget(line, area);
            return;
        }
        let mut skip = self.horizontal;
        let mut x = area.x;
        for grapheme in line.styled_graphemes(style) {
            let width = grapheme.symbol.width();
            if skip > 0 {
                skip = skip.saturating_sub(width);
                continue;
            }
            let cells = u16::try_from(width).unwrap_or(u16::MAX);
            if cells > area.right() - x {
                break;
            }
            buffer.set_string(x, area.y, grapheme.symbol, grapheme.style);
            x += cells;
        }
    }
}
