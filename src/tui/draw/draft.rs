use crate::render::sanitize;
mod item;
use crate::store::status::DraftView;
use crate::tui::style::{Icon, Skin};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::style::Stylize;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;
use unicode_width::UnicodeWidthStr;

pub(super) fn screen(
    frame: &mut Frame<'_>,
    mut area: Rect,
    draft: &DraftView,
    focus: usize,
    session: &super::Session,
) -> super::Window {
    let skin = session.skin;
    let flashing = session.flashing();
    let scroll = session.scroll();
    let p = skin.colors;
    area = revision(frame, area, draft, skin);
    let width = usize::from(area.width);
    let mut rows = Vec::new();
    let mut selected = 0..0;
    if draft.findings.is_empty() {
        rows.push(Line::styled("No findings.", p.text.bold()));
        if area.height >= 4 && (draft.limitation.is_some() || !draft.future.is_empty()) {
            rows.push(Line::default());
        }
    }
    if !draft.findings.is_empty()
        && !draft
            .findings
            .iter()
            .any(|f| session.filters().ai(&f.severity))
    {
        rows.push(Line::styled(
            "No matching AI findings. Press 0 to reset.",
            p.orange,
        ));
    }
    for (index, finding) in draft.findings.iter().enumerate() {
        if !session.filters().ai(&finding.severity) {
            continue;
        }
        let start = rows.len();
        rows.extend(item::header(finding, focus == index, width, skin));
        if focus == index {
            for line in &mut rows[start..] {
                let style = if flashing {
                    p.focus.underlined()
                } else {
                    p.focus
                };
                *line = std::mem::take(line).style(style);
            }
            push(&mut rows, &sanitize(&finding.body), width, Style::new());
            selected = start..rows.len();
        }
    }
    if let Some(limitation) = &draft.limitation {
        let start = rows.len();
        let chosen = matches!(past_findings(draft, focus), Some(super::Place::Limitation));
        push(
            &mut rows,
            &limitation_line(limitation, draft.included, chosen, skin),
            width,
            if chosen {
                p.orange.patch(p.focus)
            } else {
                p.orange
            },
        );
        if chosen {
            selected = start..rows.len();
        }
    }
    for (index, note) in draft.future.iter().enumerate() {
        let start = rows.len();
        let chosen =
            matches!(past_findings(draft, focus), Some(super::Place::Note(at)) if at == index);
        push(
            &mut rows,
            &note_line(note, chosen, skin),
            width,
            if chosen {
                p.blue.patch(p.focus)
            } else {
                p.blue
            },
        );
        if chosen {
            selected = start..rows.len();
        }
    }
    let height = usize::from(area.height);
    let offset = viewport(rows.len(), height, &selected, scroll);
    let visible: Vec<_> = rows.into_iter().skip(offset).take(height).collect();
    frame.render_widget(Paragraph::new(visible), area);
    super::Window { width, height }
}

fn revision(frame: &mut Frame<'_>, mut area: Rect, draft: &DraftView, skin: Skin) -> Rect {
    let p = skin.colors;
    if draft.diff_truncated && area.height > 0 {
        let warning = Paragraph::new(super::DIFF_WARNING).style(p.orange).bold();
        frame.render_widget(warning, Rect { height: 1, ..area });
        area.y += 1;
        area.height -= 1;
    }
    if area.height > 0 {
        let head = sanitize(&draft.head);
        let freshness = sanitize(&draft.freshness);
        let gap = skin.separator();
        let (revision, style) = match freshness.strip_prefix("stale: ") {
            Some(details) => (
                format!("stale: reviewed {head:.12}{gap}{details}"),
                p.orange.bold(),
            ),
            None if freshness.starts_with("current:") => (freshness, p.teal),
            None => (format!("Reviewed {head:.12}{gap}{freshness}"), p.muted),
        };
        let revision = match &draft.reviewer {
            Some(label) => format!("{revision}{gap}{}", sanitize(label)),
            None => revision,
        };
        let label = "PR revision";
        let lines = if label.len() + gap.width() + revision.width() <= usize::from(area.width) {
            Line::from(vec![label.into(), gap.into(), revision.into()]).into()
        } else {
            super::wrapped(&revision, area.width, 1 + u16::from(area.height >= 6))
        };
        let height = u16::try_from(lines.height()).unwrap_or(1);
        frame.render_widget(Paragraph::new(lines).style(style), Rect { height, ..area });
        area.y = area.y.saturating_add(height);
        area.height -= height;
    }
    area
}

pub(super) fn item_rows(draft: &DraftView, focus: usize, width: usize, skin: Skin) -> usize {
    let count = |text: &str| super::wrap::lines(text, width).count();
    if let Some(finding) = draft.findings.get(focus) {
        return item::header(finding, true, width, skin).len() + count(&sanitize(&finding.body));
    }
    match past_findings(draft, focus) {
        Some(super::Place::Limitation) => draft.limitation.as_ref().map_or(0, |text| {
            count(&limitation_line(text, draft.included, true, skin))
        }),
        Some(super::Place::Note(index)) => draft
            .future
            .get(index)
            .map_or(0, |note| count(&note_line(note, true, skin))),
        None => 0,
    }
}

pub(super) fn past_findings(draft: &DraftView, focus: usize) -> Option<super::Place> {
    let mut index = focus.checked_sub(draft.findings.len())?;
    if draft.limitation.is_some() {
        if index == 0 {
            return Some(super::Place::Limitation);
        }
        index -= 1;
    }
    Some(super::Place::Note(index))
}

fn limitation_line(text: &str, included: bool, chosen: bool, skin: Skin) -> String {
    let sharing = if included {
        "Included in review"
    } else {
        "Not in review"
    };
    format!(
        "{} {} What wasn't checked{}{sharing}\n{}",
        mark(chosen),
        skin.symbol(Icon::Warning),
        skin.separator(),
        sanitize(text)
    )
}

fn note_line(note: &str, chosen: bool, skin: Skin) -> String {
    format!(
        "{} {} Future improvement: {}",
        mark(chosen),
        skin.symbol(Icon::Note),
        sanitize(note)
    )
}

fn mark(selected: bool) -> &'static str {
    if selected { ">" } else { " " }
}

fn push(rows: &mut Vec<Line<'static>>, text: &str, width: usize, style: Style) {
    rows.extend(super::wrap::lines(text, width).map(|s| Line::styled(s.to_owned(), style)));
}

fn viewport(
    total: usize,
    height: usize,
    selected: &std::ops::Range<usize>,
    scroll: usize,
) -> usize {
    if height == 0 || total <= height || selected.is_empty() {
        return 0;
    }
    let span = selected.end.saturating_sub(selected.start);
    if span >= height {
        let max = span.saturating_sub(height);
        let start = selected.start.saturating_add(scroll.min(max));
        return start.min(total.saturating_sub(height));
    }
    selected.end.saturating_sub(height)
}
