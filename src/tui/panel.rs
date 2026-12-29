mod activity;
mod comparison;
mod content;
mod help;
mod view;

use super::{draw, style::Skin};
use ratatui::{crossterm::event::KeyCode, style::Style, text::Line};

enum Kind {
    Activity(Box<activity::Feed>),
    Comparison(Box<comparison::Changes>),
    Help,
    Preview,
    History(String),
    Recovery,
}

pub(super) struct Panel {
    kind: Kind,
    lines: Vec<(Style, String)>,
    offset: usize,
}

impl Panel {
    pub fn recovery(skin: Skin, reason: &str, path: &std::path::Path) -> Self {
        let p = skin.colors;
        Self {
            kind: Kind::Recovery,
            lines: vec![
                (p.orange.bold(), reason.into()),
                (p.teal, "Saved at".into()),
                (p.text, crate::render::sanitize(&path.to_string_lossy())),
            ],
            offset: 0,
        }
    }

    pub fn history(
        skin: Skin,
        label: String,
        receipts: Vec<crate::store::thread_actions::Receipt>,
    ) -> Self {
        use crate::render::sanitize;
        let p = skin.colors;
        let mut lines = Vec::new();
        if receipts.is_empty() {
            lines.push((p.muted, "No thread actions for this pull request.".into()));
        }
        let now = crate::store::now_ms();
        for row in receipts {
            let r = row.report;
            let color = match r.state.as_str() {
                "unknown" | "failed" => p.orange,
                "succeeded" => p.teal,
                _ => p.accent,
            };
            let age = crate::status::ago(now.saturating_sub(row.created));
            lines.push((
                color.bold(),
                sanitize(&format!(
                    "#{}  {}  /  {}  /  {age}",
                    r.id, row.action, r.state
                )),
            ));
            lines.push((
                p.muted,
                sanitize(&format!(
                    "Draft #{}   @{}   {}   {}",
                    row.draft, row.login, row.path, row.thread
                )),
            ));
            lines.push((p.text, sanitize(&r.message)));
            lines.push((p.text, String::new()));
        }
        Self {
            kind: Kind::History(label),
            lines,
            offset: 0,
        }
    }

    pub fn is_preview(&self) -> bool {
        matches!(self.kind, Kind::Preview)
    }

    fn rows(&self, width: usize) -> impl Iterator<Item = Line<'_>> {
        self.lines.iter().flat_map(move |(style, line)| {
            draw::wrap::lines(line, width).map(move |text| Line::styled(text, *style))
        })
    }

    pub fn handle(&mut self, code: KeyCode, width: usize, height: usize) -> bool {
        if matches!(code, KeyCode::Esc | KeyCode::Char('?'))
            || (self.is_preview() && code == KeyCode::Char('p'))
            || (self.is_comparison() && code == KeyCode::Char('C'))
            || (matches!(self.kind, Kind::History(_)) && code == KeyCode::Char('H'))
        {
            return true;
        }
        if let Kind::Comparison(changes) = &mut self.kind
            && changes.handle(code, height)
        {
            return false;
        }
        if let Kind::Activity(feed) = &mut self.kind {
            feed.scroll(code, width, height);
            return code == KeyCode::Char('L');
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
