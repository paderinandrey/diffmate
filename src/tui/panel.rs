mod content;
mod help;
mod view;

use super::{draw, style::Skin};
use ratatui::{crossterm::event::KeyCode, style::Style, text::Line};

pub(super) struct Panel {
    preview: bool,
    lines: Vec<(Style, String)>,
    offset: usize,
}

impl Panel {
    pub fn is_preview(&self) -> bool {
        self.preview
    }

    fn rows(&self, width: usize) -> impl Iterator<Item = Line<'_>> {
        self.lines.iter().flat_map(move |(style, line)| {
            draw::wrap::lines(line, width).map(move |text| Line::styled(text, *style))
        })
    }

    pub fn handle(&mut self, code: KeyCode, width: usize, height: usize) -> bool {
        if matches!(code, KeyCode::Esc | KeyCode::Char('?'))
            || (self.preview && code == KeyCode::Char('p'))
        {
            return true;
        }
        let limit = self.rows(width).count().saturating_sub(height);
        let page = height.saturating_sub(1).max(1);
        let offset = self.offset.min(limit);
        self.offset = match code {
            KeyCode::Down | KeyCode::Char('j') => offset.saturating_add(1),
            KeyCode::Up | KeyCode::Char('k') => offset.saturating_sub(1),
            KeyCode::PageDown => offset.saturating_add(page),
            KeyCode::PageUp => offset.saturating_sub(page),
            KeyCode::Home => 0,
            KeyCode::End => limit,
            _ => offset,
        }
        .min(limit);
        false
    }
}
