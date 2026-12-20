use super::model::Session;
use crate::render::sanitize;
use crate::store::status::QueueRow;
use ratatui::{Frame, crossterm::event::KeyCode, layout::Rect, text::Line, widgets::Paragraph};

#[derive(Default)]
pub(super) struct Search {
    query: String,
    cursor: usize,
}

impl Search {
    fn matches(&self, rows: &[QueueRow]) -> Vec<usize> {
        let pattern = self.query.to_ascii_lowercase();
        rows.iter()
            .enumerate()
            .filter(|(_, row)| row.label.to_ascii_lowercase().contains(&pattern))
            .map(|(index, _)| index)
            .collect()
    }

    pub fn refresh(&mut self, old: &[QueueRow], rows: &[QueueRow]) {
        let old_matches = self.matches(old);
        let id = old_matches.get(self.cursor).map(|&i| old[i].target_id);
        self.cursor = self
            .matches(rows)
            .iter()
            .position(|&i| Some(rows[i].target_id) == id)
            .unwrap_or(0);
    }

    pub fn draw(&self, frame: &mut Frame<'_>, area: Rect, session: &Session) {
        let matches = self.matches(&session.rows);
        let p = session.skin.colors;
        let mut lines = vec![Line::styled(
            format!(" / {}_", sanitize(&self.query)),
            p.panel.patch(p.accent).bold(),
        )];
        if area.height > 3 {
            lines.push(Line::styled(
                format!(" {} matches   Enter select   Esc cancel", matches.len()),
                p.muted,
            ));
        }
        let room = usize::from(area.height).saturating_sub(lines.len());
        let start = (self.cursor + 1).saturating_sub(room);
        for (i, &index) in matches.iter().enumerate().skip(start).take(room) {
            let row = &session.rows[index];
            let label = sanitize(&row.label);
            let state = sanitize(&row.latest);
            let mark = if self.cursor == i { ">" } else { " " };
            let style = if self.cursor == i { p.focus } else { p.text };
            lines.push(Line::styled(format!("{mark} {label}  {state}"), style));
        }
        if matches.is_empty() {
            lines.push(Line::styled(" No matching PRs", p.orange));
        }
        frame.render_widget(Paragraph::new(lines), area);
    }
}

impl Session {
    pub(super) fn type_search(&mut self, code: KeyCode) {
        let Some(search) = &mut self.search else {
            return;
        };
        match code {
            KeyCode::Esc => {}
            KeyCode::Enter => {
                let Some(&index) = search.matches(&self.rows).get(search.cursor) else {
                    return;
                };
                self.selected = index;
            }
            KeyCode::Char(ch) if !ch.is_control() => {
                search.query.push(ch);
                search.cursor = 0;
                return;
            }
            KeyCode::Backspace => {
                search.query.pop();
                search.cursor = 0;
                return;
            }
            KeyCode::Down | KeyCode::Up => {
                let last = search.matches(&self.rows).len().saturating_sub(1);
                search.cursor = if code == KeyCode::Down {
                    (search.cursor + 1).min(last)
                } else {
                    search.cursor.saturating_sub(1)
                };
                return;
            }
            _ => return,
        }
        self.search = None;
        self.panel_generation += 1;
    }
}
