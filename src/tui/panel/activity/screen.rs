mod header;

use super::{Feed, rows};
use crate::tui::draw;
use ratatui::{Frame, layout::Rect, text::Line, widgets::Paragraph};

impl Feed {
    pub(in crate::tui::panel) fn screen(
        &self,
        frame: &mut Frame<'_>,
        mut area: Rect,
        watching: bool,
    ) -> draw::Window {
        let skin = self.skin;
        let p = skin.colors;
        let width = usize::from(area.width);
        let bars = header::bars(&self.snapshot, skin, watching, width);
        for (text, style) in bars {
            if area.height < 2 {
                break;
            }
            frame.render_widget(
                Paragraph::new(text).style(style),
                Rect { height: 1, ..area },
            );
            area.y += 1;
            area.height -= 1;
        }
        if area.height >= 3 {
            area.height -= 1;
            let position = if self.first == 0 && self.skip == 0 {
                "Following".into()
            } else {
                format!("{}/{}", self.first + 1, self.snapshot.events.len())
            };
            let footer = if width < 68 {
                format!(" Esc back   Home latest   {position}")
            } else {
                format!(" Esc back   Home latest   j/k scroll   PgUp PgDn   {position}")
            };
            frame.render_widget(
                Paragraph::new(footer).style(p.panel.patch(p.teal)),
                Rect {
                    y: area.bottom(),
                    height: 1,
                    ..area
                },
            );
        }
        let height = usize::from(area.height);
        let mut visible = Vec::new();
        if self.snapshot.events.is_empty() {
            visible.push(Line::styled(" No review events yet", p.text.bold()));
            let hint = " Direct requests and manual reviews will appear here.";
            visible.push(Line::styled(hint, p.muted));
        }
        for (index, event) in self.snapshot.events.iter().enumerate().skip(self.first) {
            let lines = rows::event(event, skin, width);
            let offset = if index == self.first {
                self.skip.min(lines.len().saturating_sub(1))
            } else {
                0
            };
            visible.extend(lines.into_iter().skip(offset));
            if visible.len() >= height {
                break;
            }
        }
        frame.render_widget(Paragraph::new(visible), area);
        draw::Window { width, height }
    }
}
