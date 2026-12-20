mod chrome;
mod draft;
mod queue;
pub(super) mod wrap;

pub(super) const DIFF_WARNING: &str = "Warning: diff.patch was truncated";

pub(super) enum Place {
    Limitation,
    Note(usize),
}

pub(super) fn past_findings(
    draft: &crate::store::status::DraftView,
    focus: usize,
) -> Option<Place> {
    draft::past_findings(draft, focus)
}

pub(super) fn item_rows(
    draft: &crate::store::status::DraftView,
    focus: usize,
    width: usize,
    skin: super::style::Skin,
) -> usize {
    draft::item_rows(draft, focus, width, skin)
}

use super::model::Session;
use crate::render::sanitize;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Text;
use ratatui::widgets::Paragraph;

pub(super) struct Window {
    pub width: usize,
    pub height: usize,
}

impl Window {
    pub(super) const fn empty() -> Self {
        Self {
            width: 0,
            height: 0,
        }
    }
}

pub(super) fn screen(frame: &mut Frame<'_>, session: &Session, running: bool) -> Window {
    let mut area = frame.area();
    let p = session.skin.colors;
    frame.render_widget(Paragraph::new("").style(p.text), area);
    if running && area.height > 1 {
        area.height -= 1;
        let bar = ratatui::layout::Rect {
            y: area.bottom(),
            height: 1,
            ..area
        };
        let label = format!("{} runner: tui", session.skin.spinner());
        frame.render_widget(Paragraph::new(label).style(p.accent), bar);
    }
    if let Some(confirm) = session.confirm_modal() {
        super::confirm::draw(frame, confirm, area, session.skin);
        return Window::empty();
    }
    if let Some(search) = &session.search {
        search.draw(frame, area, session);
        return Window::empty();
    }
    if let Some(panel) = &session.panel {
        return panel.screen(frame, area, session);
    }
    if area.height >= 9 {
        chrome::draw(frame, &mut area, session);
    }
    if let Some(report) = session.publication_report() {
        bottom(frame, &mut area, &sanitize(&report.text), p.teal.bold());
    }
    if let Some(notice) = session.notice().filter(|s| !s.is_empty()) {
        bottom(frame, &mut area, &sanitize(notice), p.orange.bold());
    }
    if let Some((draft, focus)) = session.draft() {
        return draft::screen(
            frame,
            area,
            draft,
            focus,
            session.scroll(),
            session.skin,
            session.flashing(),
        );
    }
    queue::screen(frame, session, area);
    Window::empty()
}

fn bottom(frame: &mut Frame<'_>, area: &mut Rect, text: &str, style: Style) {
    if area.height <= 1 || area.width == 0 {
        return;
    }
    let lines = wrapped(text, area.width, area.height.div_ceil(2));
    let height = u16::try_from(lines.height()).unwrap_or(area.height - 1);
    area.height -= height;
    let bar = Rect {
        y: area.bottom(),
        height,
        ..*area
    };
    frame.render_widget(Paragraph::new(lines).style(style), bar);
}

pub(super) fn wrapped(text: &str, width: u16, limit: u16) -> Text<'_> {
    wrap::lines(text, usize::from(width))
        .take(usize::from(limit))
        .collect()
}
