use super::Session;
use crate::{error::Error, tui::edit};
impl Session {
    pub(in crate::tui) async fn compose_reply(&mut self) -> Result<Option<String>, Error> {
        let edit = edit::run(
            self.editor.as_deref(),
            &self.cache,
            &edit::Piece::Reply,
            self.live,
            &mut self.file_seq,
            &*self.editor_launch,
        )
        .await?;
        self.repaint = self.live;
        let (reason, path) = match edit {
            edit::Edited::Note(body, path) => {
                let text = body.replace("\r\n", "\n");
                let reason = if text.trim().is_empty() {
                    "The reply is empty."
                } else if text.len() > 65_536 {
                    "Shorten your reply to 64 KiB or less."
                } else if crate::render::sanitize(&text) != text {
                    "Remove control characters from the reply."
                } else {
                    tokio::fs::remove_file(&path)
                        .await
                        .map_err(Error::io("remove reply file"))?;
                    return Ok(Some(text));
                };
                (reason, path)
            }
            edit::Edited::RejectedReply(reason, path) => (reason, path),
            other => {
                let reason = match other {
                    edit::Edited::Message(reason) | edit::Edited::UnavailableReply(reason) => {
                        reason
                    }
                    _ => "Reply cancelled.",
                };
                self.set_notice(reason.into());
                return Ok(None);
            }
        };
        self.panel = Some(crate::tui::panel::Panel::recovery(self.skin, reason, &path));
        self.panel_generation += 1;
        self.set_notice(format!("{reason} Saved at {}", path.display()));
        Ok(None)
    }
}
