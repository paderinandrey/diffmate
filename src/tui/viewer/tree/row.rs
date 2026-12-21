use super::Row;
use crate::{config::Icons, tui::style::Skin};
use ratatui::{Frame, layout::Rect, text::Line, widgets::Paragraph};

impl Row {
    pub(super) fn draw(
        &self,
        frame: &mut Frame<'_>,
        labels: Rect,
        counts: Rect,
        active: bool,
        known: bool,
        skin: Skin,
    ) {
        let p = skin.colors;
        let style = if active {
            p.focus
        } else if self.file.is_none() {
            p.blue.bold()
        } else {
            p.text
        };
        frame.render_widget(
            Paragraph::new(self.label_line(active, skin, labels.width)).style(style),
            labels,
        );
        let gh = if known {
            self.counts.open.to_string()
        } else {
            "?".into()
        };
        let numbers = format!("{:>6}{gh:>9}", self.counts.ai);
        frame.render_widget(
            Paragraph::new(numbers).style(if active { p.focus } else { p.teal }),
            counts,
        );
    }

    fn label_line(&self, selected: bool, skin: Skin, width: u16) -> Line<'static> {
        let arrow = if selected { ">" } else { " " };
        let ascii = skin.icons == Icons::Ascii;
        let mark = match (self.file, self.folded, ascii) {
            (Some(_), _, _) => " ",
            (_, true, true) => "+",
            (_, false, true) => "-",
            (_, true, false) => "▸",
            (_, false, false) => "▾",
        };
        let pad = "  ".repeat(self.depth.min(usize::from(width) / 4));
        Line::raw(format!("{arrow} {pad}{mark} {}", self.label))
    }
}
