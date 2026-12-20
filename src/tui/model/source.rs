use super::Session;
use crate::tui::{post::Mode, viewer::source};
impl Session {
    pub(in crate::tui) async fn source<H, G: crate::git::Git>(
        &mut self,
        mode: &Mode<'_, H, G>,
        editor: bool,
    ) {
        let Mode::On { git, paths, .. } = *mode else {
            return;
        };
        let Some(draft) = self.displayed_draft().cloned() else {
            return;
        };
        let Some(view) = self.viewer.as_mut() else {
            return;
        };
        let result = if editor {
            let Some(place) = view.location(&draft, paths) else {
                self.set_notice("Select a source line or inline comment.".into());
                return;
            };
            self.file_seq = self.file_seq.saturating_add(1);
            self.repaint = self.live;
            source::open(
                git,
                place,
                self.editor.as_deref(),
                &self.cache,
                self.file_seq,
                self.live,
                &*self.editor_launch,
            )
            .await
        } else {
            view.context(git, paths, &draft, self.skin.colors.text.fg.is_some())
                .await
        };
        self.panel_generation += 1;
        if let Err(message) = result {
            self.set_notice(message);
        }
    }
}
