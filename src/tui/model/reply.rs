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
        let message = match edit {
            edit::Edited::Note(body, path) => {
                tokio::fs::remove_file(&path)
                    .await
                    .map_err(Error::io("remove reply file"))?;
                let text = body.replace("\r\n", "\n");
                if text.trim().is_empty()
                    || text.len() > 65_536
                    || crate::render::sanitize(&text) != text
                {
                    "Reply must be nonempty plain UTF-8 text up to 64 KiB."
                } else {
                    return Ok(Some(text));
                }
            }
            edit::Edited::Message(reason) => reason,
            _ => "Reply cancelled.",
        };
        self.set_notice(message.into());
        Ok(None)
    }
}
