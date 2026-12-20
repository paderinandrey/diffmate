mod code;
mod notes;
mod segment;
mod title;

use super::{Entry, Viewer};
use crate::store::status::DraftView;
use crate::tui::style::Skin;
use ratatui::{Frame, layout::Rect, text::Line};

enum Display {
    Source(usize),
    Text(Line<'static>),
}

impl Viewer {
    fn block(&self, i: usize, draft: &DraftView, width: u16, skin: Skin) -> Vec<Display> {
        match self.entries[i] {
            Entry::Code(pair) => {
                let mut block = vec![Display::Source(i)];
                let missing = |index: usize| self.current().rows[index].no_newline;
                let side = match (
                    pair.left.is_some_and(missing),
                    pair.right.is_some_and(missing),
                ) {
                    (true, true) => "BOTH",
                    (true, false) => "LEFT",
                    (false, true) => "RIGHT",
                    (false, false) => return block,
                };
                block.push(Display::Text(Line::styled(
                    format!("  {side}  \\ No newline at end of file"),
                    skin.colors.muted,
                )));
                block
            }
            Entry::Empty => vec![Display::Text(Line::styled(
                "No text hunks in the saved patch.",
                skin.colors.muted,
            ))],
            other => self
                .notes(other, draft, width, skin, i == self.cursor)
                .into_iter()
                .map(Display::Text)
                .collect(),
        }
    }

    fn visible(&mut self, draft: &DraftView, width: u16, skin: Skin) -> Vec<Display> {
        let selected = self.block(self.cursor, draft, width, skin);
        self.max_scroll = selected.len().saturating_sub(self.height);
        self.scroll = self.scroll.min(self.max_scroll);
        let above = (self.height / 3).min(self.height.saturating_sub(selected.len()));
        let mut visible = Vec::new();
        for i in (0..self.cursor).rev() {
            if visible.len() >= above {
                break;
            }
            visible.extend(
                self.block(i, draft, width, skin)
                    .into_iter()
                    .rev()
                    .take(above - visible.len()),
            );
        }
        visible.reverse();
        visible.extend(selected.into_iter().skip(self.scroll).take(self.height));
        for i in self.cursor + 1..self.entries.len() {
            if visible.len() >= self.height {
                break;
            }
            visible.extend(
                self.block(i, draft, width, skin)
                    .into_iter()
                    .take(self.height - visible.len()),
            );
        }
        visible
    }

    pub fn screen(&mut self, frame: &mut Frame<'_>, mut area: Rect, draft: &DraftView, skin: Skin) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        self.resize(draft, area.width);
        self.title(frame, &mut area, skin);
        self.height = usize::from(area.height);
        let rows = self.visible(draft, area.width, skin);
        for (y, row) in (area.y..area.bottom()).zip(rows) {
            let rect = Rect {
                y,
                height: 1,
                ..area
            };
            match row {
                Display::Text(line) => frame.render_widget(line, rect),
                Display::Source(i) => self.code(frame, rect, i, skin, draft),
            }
        }
    }
}
