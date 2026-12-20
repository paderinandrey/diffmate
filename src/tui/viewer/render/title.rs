use super::super::{Layout, Viewer};
use crate::tui::style::Skin;
use ratatui::{Frame, layout::Rect, widgets::Paragraph};
impl Viewer {
    fn thread_status(&self) -> String {
        let Some(threads) = &self.threads else {
            return "GitHub threads unavailable".into();
        };
        if !self.show_threads {
            return "GitHub threads hidden".into();
        }
        let state = if threads.matched {
            ""
        } else {
            " / head mismatch or unknown"
        };
        let more = if threads.truncated {
            " / truncated"
        } else {
            ""
        };
        let n = threads.items.len();
        let noun = if n == 1 { "thread" } else { "threads" };
        format!("GitHub snapshot  {n} {noun}{state}{more}")
    }

    pub(super) fn title(&self, frame: &mut Frame<'_>, area: &mut Rect, skin: Skin) {
        let p = skin.colors;
        if area.height >= 2 {
            let mode = if self.layout == Layout::Paired {
                "Side by side"
            } else if self.paired {
                "Unified (narrow)"
            } else {
                "Unified"
            };
            let context = if self.expanded.is_some() {
                "  +context"
            } else {
                ""
            };
            let name = self.current().label();
            let title = format!(
                "{} {}/{}  {name}  /  {mode}{context}",
                if self.active { ">" } else { " " },
                self.file + 1,
                self.files.len()
            );
            let style = if self.active { p.accent.bold() } else { p.blue };
            frame.render_widget(
                Paragraph::new(title).style(style.patch(p.panel)),
                Rect { height: 1, ..*area },
            );
            area.y += 1;
            area.height -= 1;
        }
        if area.height >= 4 {
            let status = self.thread_status();
            frame.render_widget(
                Paragraph::new(status).style(p.muted),
                Rect { height: 1, ..*area },
            );
            area.y += 1;
            area.height -= 1;
        }
    }
}
