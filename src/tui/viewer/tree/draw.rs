use super::{Viewer, summary};
use crate::{store::status::DraftView, tui::style::Skin};
use ratatui::{Frame, layout::Rect, widgets::Paragraph};

impl Viewer {
    pub fn tree_screen(
        &mut self,
        frame: &mut Frame<'_>,
        mut area: Rect,
        draft: &DraftView,
        skin: Skin,
    ) {
        let Some(tree) = &mut self.tree else { return };
        if area.is_empty() {
            return;
        }
        let p = skin.colors;
        let selected = &tree.rows[tree.visible[tree.cursor]];
        let name = selected
            .file
            .map_or_else(|| selected.label.clone(), |i| self.files[i].label());
        let wide = area.width >= 100;
        let mut pane = area;
        if wide {
            pane.width = area.width / 2;
            area.x += pane.width + 1;
            area.width -= pane.width + 1;
        }
        let cols = if pane.width >= 34 { 15 } else { 0 };
        let mut labels = Rect {
            width: pane.width - cols,
            height: 1,
            ..pane
        };
        let mut counts = Rect {
            x: labels.right(),
            width: cols,
            ..labels
        };
        if pane.height >= 3 {
            let header = format!(
                " Changed files  {}  /  {} viewed",
                self.files.len(),
                self.viewed.len()
            );
            frame.render_widget(Paragraph::new(header).style(p.accent.bold()), labels);
            let header = if self.filters.github() {
                "    AI  Matches"
            } else {
                "    AI  Open GH"
            };
            frame.render_widget(Paragraph::new(header).style(p.muted), counts);
            labels.y += 1;
            counts.y += 1;
            pane.height -= 1;
        }
        if pane.height >= 3 {
            let status = if draft.diff_truncated {
                "TRUNCATED  "
            } else {
                ""
            };
            let footer = format!(" {status}{name}");
            let last = Rect {
                y: labels.y + pane.height - 1,
                height: 1,
                ..pane
            };
            frame.render_widget(Paragraph::new(footer).style(p.panel.patch(p.teal)), last);
            pane.height -= 1;
        }
        tree.height = usize::from(pane.height);
        let start = tree
            .cursor
            .saturating_sub(tree.height / 2)
            .min(tree.visible.len().saturating_sub(tree.height));
        for (i, &row) in tree
            .visible
            .iter()
            .enumerate()
            .skip(start)
            .take(tree.height)
        {
            let row = &tree.rows[row];
            let active = i == tree.cursor;
            let viewed = row.file.is_some_and(|file| self.viewed.contains(&file));
            row.draw(
                frame,
                [labels, counts],
                active,
                self.threads.is_some(),
                viewed,
                skin,
            );
            labels.y += 1;
            counts.y += 1;
        }
        if wide {
            let selected = tree.visible[tree.cursor];
            summary::draw(frame, area, self, draft, selected, skin);
        }
    }
}
