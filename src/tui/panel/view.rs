use super::Panel;
use crate::render::sanitize;
use crate::tui::{draw, model::Session, style::Icon};
use ratatui::{Frame, layout::Rect, style::Style, widgets::Paragraph};

impl Panel {
    fn title(&self, session: &Session) -> String {
        let skin = session.skin;
        match &self.kind {
            super::Kind::Comparison(changes) if changes.code => format!(
                " Code  {:.12} -> {:.12}  /  Tab findings  /  read only",
                changes.base, changes.head
            ),
            super::Kind::Comparison(_) => " Review changes  /  Tab code  /  read only".into(),
            super::Kind::History(label) => {
                format!(" Thread actions  /  {}  /  read only", sanitize(label))
            }
            super::Kind::Recovery => " Reply not sent".into(),
            super::Kind::Preview => {
                let label = session.rows.get(session.selected).map_or("", |r| &r.label);
                format!(
                    " {} Preview  /  {}  /  read only",
                    skin.symbol(Icon::Preview),
                    sanitize(label)
                )
            }
            super::Kind::Help | super::Kind::Activity(_) => {
                format!(" {} Keyboard shortcuts", skin.symbol(Icon::Help))
            }
        }
    }

    pub(in crate::tui) fn screen(
        &self,
        frame: &mut Frame<'_>,
        mut area: Rect,
        session: &Session,
    ) -> draw::Window {
        if let super::Kind::Activity(feed) = &self.kind {
            return feed.screen(frame, area, session.watching);
        }
        let skin = session.skin;
        let p = skin.colors;
        if area.height >= 2 {
            bar(
                frame,
                &mut area,
                self.title(session),
                p.panel.patch(p.accent).bold(),
            );
        }
        if (self.is_preview() || self.is_comparison())
            && let Some((draft, _)) = session.draft()
        {
            if draft.diff_truncated && area.height > 1 {
                bar(
                    frame,
                    &mut area,
                    draw::DIFF_WARNING.to_owned(),
                    p.orange.bold(),
                );
            }
            if area.height >= 4 {
                bar(
                    frame,
                    &mut area,
                    if draft.freshness.starts_with("current:") {
                        sanitize(&draft.freshness)
                    } else {
                        format!(
                            "{}  /  reviewed {:.12}",
                            sanitize(&draft.freshness),
                            sanitize(&draft.head)
                        )
                    },
                    if draft.freshness.starts_with("stale:") {
                        p.orange.bold()
                    } else {
                        p.muted
                    },
                );
            }
        }
        let width = usize::from(area.width);
        let footer = u16::from(area.height >= 3);
        area.height -= footer;
        let height = usize::from(area.height);
        if let super::Kind::Comparison(changes) = &self.kind
            && changes.code
        {
            changes.patch.draw(frame, area, skin);
            if footer != 0 {
                let mut bottom = Rect {
                    y: area.bottom(),
                    height: 1,
                    ..area
                };
                bar(
                    frame,
                    &mut bottom,
                    " Esc back   Tab findings   , . file   Arrows / PgUp PgDn scroll".into(),
                    p.panel.patch(p.teal),
                );
            }
            return draw::Window { width, height };
        }
        let total = self.rows(width).count();
        let offset = self.offset.min(total.saturating_sub(height));
        let visible: Vec<_> = self.rows(width).skip(offset).take(height).collect();
        frame.render_widget(Paragraph::new(visible), area);
        if footer != 0 {
            let line = format!(
                " Esc back   {}/{}   PgUp PgDn scroll",
                (offset + height).min(total),
                total
            );
            frame.render_widget(
                Paragraph::new(line).style(p.panel.patch(p.teal)),
                Rect {
                    y: area.bottom(),
                    height: 1,
                    ..area
                },
            );
        }
        draw::Window { width, height }
    }
}

fn bar(frame: &mut Frame<'_>, area: &mut Rect, text: String, style: Style) {
    frame.render_widget(
        Paragraph::new(text).style(style),
        Rect { height: 1, ..*area },
    );
    area.y += 1;
    area.height -= 1;
}
