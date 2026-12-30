use super::{Session, bottom};
use crate::render::sanitize;
use crate::tui::style::Icon;
use ratatui::{
    Frame,
    layout::Rect,
    style::Stylize,
    text::{Line, Span},
    widgets::Paragraph,
};

mod shortcuts;

pub(super) fn draw(frame: &mut Frame<'_>, area: &mut Rect, session: &Session) {
    let skin = session.skin;
    let p = skin.colors;
    let row = session.rows.get(session.selected);
    let (title, right) = if let Some((draft, focus)) = session.draft() {
        let label = row.map_or("", |r| &r.label);
        let title = format!(
            " {} Draft  /  {}",
            skin.symbol(Icon::Draft),
            sanitize(label)
        );
        let total = draft.findings.len();
        let decided = draft
            .findings
            .iter()
            .filter(|f| f.decision != "undecided")
            .count();
        let right = if total == 0 {
            if session.viewer.as_ref().is_some_and(|view| {
                view.in_tree() || (view.active && !super::dual_pane(area.width, view))
            }) {
                "No findings ".to_owned()
            } else {
                String::new()
            }
        } else {
            let bar = if area.width >= 76 {
                skin.progress(decided, total)
            } else {
                String::new()
            };
            format!("{bar}{decided}/{total} decided ")
        };
        let keys = shortcuts::draft(session, draft, focus);
        bottom(frame, area, &keys, p.panel.patch(p.muted));
        (title, right)
    } else {
        let title = format!(
            " {} diffmate  /  Review queue  ({})",
            skin.symbol(Icon::Repo),
            session.rows.len()
        );
        let right = if session.watching {
            format!("{} Watching ", skin.symbol(Icon::Watch))
        } else {
            String::new()
        };
        bottom(
            frame,
            area,
            &shortcuts::queue(skin, session),
            p.panel.patch(p.muted),
        );
        (title, right)
    };
    let right = Line::from(right).style(p.teal).bold();
    let right_width = u16::try_from(right.width()).unwrap_or(0);
    let mut bar = Rect { height: 1, ..*area };
    if bar.width.saturating_sub(right_width) >= 25 {
        bar.width -= right_width;
        frame.render_widget(
            Paragraph::new(right).style(p.panel),
            Rect {
                x: bar.right(),
                width: right_width,
                ..bar
            },
        );
    }
    frame.render_widget(
        Paragraph::new(title).style(p.panel.patch(p.accent)).bold(),
        bar,
    );
    area.y += 1;
    area.height -= 1;
    if !session.on_draft() && area.height >= 11 {
        let mut counts = [0_usize; 4];
        for row in &session.rows {
            counts[row.category()] += 1;
        }
        let mut summary = Line::from(vec![
            Span::styled(format!("  Attention {}    ", counts[0]), p.orange),
            Span::styled(format!("Ready {}    ", counts[1]), p.green),
            Span::styled(format!("Active {}    ", counts[2]), p.accent),
        ]);
        if counts[3] > 0 {
            summary.push_span(Span::styled(format!("Other {}", counts[3]), p.muted));
        }
        frame.render_widget(Paragraph::new(summary), Rect { height: 1, ..*area });
        area.y += 1;
        area.height -= 1;
    }
}
