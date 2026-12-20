use super::super::Note;
use super::super::{Entry, Viewer};
use crate::store::status::DraftView;
use crate::tui::style::Skin;
use ratatui::{Frame, layout::Rect, widgets::Paragraph};

fn number(n: Option<u32>) -> String {
    n.map_or_else(|| "    ".to_string(), |n| format!("{n:>4}"))
}

impl Viewer {
    pub(super) fn code(
        &self,
        frame: &mut Frame<'_>,
        area: Rect,
        i: usize,
        skin: Skin,
        draft: &DraftView,
    ) {
        let Entry::Code(pair) = self.entries[i] else {
            return;
        };
        let lines = &self.current().rows;
        let Some(index) = pair.left.or(pair.right) else {
            return;
        };
        let selected = i == self.cursor
            || (i < self.cursor
                && self.entries[i + 1..=self.cursor]
                    .iter()
                    .all(|r| matches!(r, Entry::Inline(_))));
        let p = skin.colors;
        if lines[index].header() {
            let style = if selected {
                p.focus.patch(p.accent)
            } else {
                p.muted.patch(p.panel)
            };
            frame.render_widget(Paragraph::new(lines[index].code.clone()).style(style), area);
        } else if self.layout == super::super::Layout::Paired {
            let side = match self.entries[self.cursor] {
                Entry::Inline(Note::Agent(i)) => draft.findings[i].side.as_deref(),
                Entry::Inline(Note::Thread(i)) => self
                    .threads
                    .as_ref()
                    .and_then(|d| d.items[i].side.as_deref()),
                _ => None,
            };
            let half = area.width / 2;
            let left = Rect {
                width: half,
                ..area
            };
            let right = Rect {
                x: area.x + half + 1,
                width: area.width - half - 1,
                ..area
            };
            if let Some(idx) = pair.left {
                self.segment(
                    frame,
                    left,
                    &lines[idx],
                    &number(lines[idx].left),
                    selected && side != Some("RIGHT"),
                    skin,
                );
            }
            frame.render_widget(
                Paragraph::new("|").style(p.muted),
                Rect {
                    x: area.x + half,
                    width: 1,
                    ..area
                },
            );
            if let Some(idx) = pair.right {
                self.segment(
                    frame,
                    right,
                    &lines[idx],
                    &number(lines[idx].right),
                    selected && side != Some("LEFT"),
                    skin,
                );
            }
        } else {
            let line = &lines[index];
            let gutter = format!("{} {}", number(line.left), number(line.right));
            self.segment(frame, area, line, &gutter, selected, skin);
        }
    }
}
