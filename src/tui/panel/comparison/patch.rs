use crate::{render::sanitize, tui::style::Skin};
use ratatui::{Frame, crossterm::event::KeyCode, layout::Rect, widgets::Paragraph};

pub(in crate::tui::panel) struct Patch {
    text: String,
    lines: Vec<usize>,
    files: Vec<usize>,
    top: usize,
    left: u16,
}

impl Patch {
    pub(super) fn new(data: Result<Vec<u8>, String>) -> Self {
        let text = match data {
            Ok(bytes) if bytes.is_empty() => "No code changes.".into(),
            Ok(bytes) => sanitize(&String::from_utf8_lossy(&bytes)),
            Err(reason) => sanitize(&reason),
        };
        let mut lines = Vec::new();
        let mut files = Vec::new();
        let mut offset = 0;
        for line in text.split_inclusive('\n') {
            if line.starts_with("diff --git ") {
                files.push(lines.len());
            }
            lines.push(offset);
            offset += line.len();
        }
        Self {
            text,
            lines,
            files,
            top: 0,
            left: 0,
        }
    }

    pub(super) fn summary(&self) -> String {
        if self.files.is_empty() {
            self.text.lines().next().unwrap_or_default().to_owned()
        } else {
            format!("{} changed files", self.files.len())
        }
    }

    pub(super) fn navigate(&mut self, key: KeyCode, height: usize) {
        use KeyCode::{Char, Down, End, Home, Left, PageDown, PageUp, Right, Up};
        let page = height.saturating_sub(1).max(1);
        let last = self.lines.len().saturating_sub(height.max(1));
        let bottom = last.max(self.top);
        match key {
            Down | Char('j') => self.top = self.top.saturating_add(1).min(bottom),
            Up | Char('k') => self.top = self.top.saturating_sub(1),
            PageDown => self.top = self.top.saturating_add(page).min(bottom),
            PageUp => self.top = self.top.saturating_sub(page),
            Home => self.top = 0,
            End => self.top = last,
            Left => self.left = self.left.saturating_sub(12),
            Right => self.left = self.left.saturating_add(12),
            Char(',' | '.') if !self.files.is_empty() => {
                self.left = 0;
                let n = self.files.len();
                let current = self
                    .files
                    .partition_point(|&i| i <= self.top)
                    .saturating_sub(1);
                let step = if key == Char('.') { 1 } else { n - 1 };
                self.top = self.files[(current + step) % n];
            }
            _ => {}
        }
    }

    pub(in crate::tui::panel) fn draw(&self, frame: &mut Frame<'_>, mut area: Rect, skin: Skin) {
        let p = skin.colors;
        let height = usize::from(area.height);
        area.height = 1;
        let Some(&offset) = self.lines.get(self.top) else {
            return;
        };
        for text in self.text[offset..].lines().take(height) {
            let style = if text.starts_with("diff --git ") {
                p.accent.bold()
            } else if text.starts_with("@@") {
                p.blue
            } else if text.starts_with('+') {
                p.green
            } else if text.starts_with('-') {
                p.red
            } else {
                p.text
            };
            frame.render_widget(
                Paragraph::new(text).style(style).scroll((0, self.left)),
                area,
            );
            area.y += 1;
        }
    }
}
