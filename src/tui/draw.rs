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

pub(super) fn screen(frame: &mut Frame<'_>, session: &mut Session, running: bool) -> Window {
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
    if let Some(menu) = &session.filter_menu
        && let Some((draft, _)) = session.draft()
    {
        menu.draw(frame, area, session.skin, draft, session.threads());
        return Window::empty();
    }
    if let Some(draft) = session.displayed_draft().cloned() {
        let focus = session.draft().map_or(0, |(_, i)| i);
        if let Some(view) = session.viewer.as_mut() {
            view.align(&draft, focus);
        }
    }
    if area.height >= 9 {
        chrome::draw(frame, &mut area, session);
    }
    if let Some((draft, _)) = session.draft()
        && session.filters().active()
        && area.height > 1
    {
        let label = session.filters().summary(draft, session.threads());
        let bar = format!(" Filters   {label}   0 reset");
        frame.render_widget(
            Paragraph::new(bar).style(p.yellow.bold()),
            Rect { height: 1, ..area },
        );
        area.y += 1;
        area.height -= 1;
    }
    if let Some(report) = session.publication_report() {
        bottom(frame, &mut area, &sanitize(&report.text), p.teal.bold());
    }
    if let Some(super::diff_search::DiffQuery::Prompt { text, .. }) = &session.diff_query {
        bottom(
            frame,
            &mut area,
            &sanitize(&format!("/{text}")),
            p.orange.bold(),
        );
    }
    if let Some(notice) = session.notice().filter(|s| !s.is_empty()) {
        bottom(frame, &mut area, &sanitize(notice), p.orange.bold());
    }
    if diff(frame, &mut area, session) {
        return Window::empty();
    }
    if let Some((draft, focus)) = session.draft() {
        return draft::screen(frame, area, draft, focus, session);
    }
    queue::screen(frame, session, area);
    Window::empty()
}

fn dual_pane(width: u16, view: &super::viewer::Viewer) -> bool {
    width >= 110 && !(view.active && view.paired)
}

fn diff(frame: &mut Frame<'_>, area: &mut Rect, session: &mut Session) -> bool {
    let p = session.skin.colors;
    if let Some(draft) = session.displayed_draft().cloned()
        && let Some(view) = session.viewer.as_mut()
    {
        if view.in_tree() {
            view.tree_screen(frame, *area, &draft, session.skin);
            return true;
        }
        let dual = dual_pane(area.width, view);
        if dual || view.active {
            let left = if dual { area.width.min(160) * 2 / 5 } else { 0 };
            if view.active && !dual && area.height > 1 {
                let alert = if draft.diff_truncated {
                    "TRUNCATED  "
                } else {
                    ""
                };
                let fresh = sanitize(&draft.freshness);
                let (text, style) = if fresh.starts_with("current:") && !draft.diff_truncated {
                    (fresh, p.teal)
                } else {
                    let head = sanitize(&draft.head);
                    let details = fresh.strip_prefix("stale: ").unwrap_or(&fresh);
                    let status = if fresh.starts_with("stale:") {
                        "stale: "
                    } else {
                        ""
                    };
                    (
                        format!("{alert}{status}reviewed {head:.12}  /  {details}"),
                        p.orange.bold(),
                    )
                };
                frame.render_widget(
                    Paragraph::new(text).style(style),
                    Rect { height: 1, ..*area },
                );
                area.y += 1;
                area.height -= 1;
            }
            let mut right = *area;
            if dual {
                right.x += left + 1;
                right.width -= left + 1;
                let border = vec![ratatui::text::Line::raw("|"); usize::from(area.height)];
                frame.render_widget(
                    Paragraph::new(border).style(p.muted),
                    Rect {
                        x: area.x + left,
                        width: 1,
                        ..*area
                    },
                );
            }
            if !view.active && view.agent().is_none() && !draft.findings.is_empty() {
                frame.render_widget(
                    Paragraph::new("No diff anchor selected.\nTab to browse the patch.")
                        .style(p.muted),
                    right,
                );
            } else {
                view.screen(frame, right, &draft, session.skin);
            }
            if !dual {
                return true;
            }
            area.width = left;
        }
    }
    false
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
