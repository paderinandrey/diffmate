#[rustfmt::skip]
mod body {
use crate::error::Error;
use crate::paths::create_private_dir_async;
use super::super::spawn::Editor;
use std::io::{self, stdout};
use std::path::{Path, PathBuf};
use tokio::io::AsyncWriteExt;

pub enum Piece {
    Reply,
    Finding(crate::store::status::DraftFinding),
    Note { draft_id: i64, index: usize, text: String },
}
pub enum Edited {
    Same,
    Finding(String, String, PathBuf),
    Note(String, PathBuf),
    Message(&'static str),
    RejectedReply(&'static str, PathBuf),
    UnavailableReply(&'static str),
}
const FAILED: &str = "the editor could not be started";
const SHAPE: &str = "the editor file must be a title, a blank line, and a body";

pub async fn run(editor: Option<&str>, cache: &Path, piece: &Piece, live: bool, file_seq: &mut u64, spawn: &dyn Editor) -> Result<Edited, Error> {
    let Some(editor) = editor.filter(|value| value.bytes().any(|byte| !byte.is_ascii_whitespace())) else {
        return Ok(Edited::Message("EDITOR is not set"));
    };
    let argv: Vec<String> = editor.split(|c: char| c.is_ascii_whitespace()).filter(|part| !part.is_empty()).map(String::from).collect();
    let Some(path) = named(cache, piece, file_seq) else { return Ok(Edited::Message(FAILED)); };
    let original = bytes(piece);
    if let Err(error) = write_private(&path, &original).await {
        return Err(Error::io("write the editor file")(error));
    }
    let held = live.then(Hold::suspend);
    let outcome = spawn.launch(&argv, &path).await;
    drop(held);
    let saved = match outcome.as_ref() {
        Ok(status) if status.success() => match tokio::fs::read(&path).await {
            Ok(bytes) => Some(bytes),
            Err(error) if matches!(piece, Piece::Reply) => {
                let reason = if error.kind() == io::ErrorKind::NotFound {
                    "The editor removed the reply file. Nothing sent."
                } else {
                    "Could not read the edited reply. Nothing sent."
                };
                return Ok(Edited::UnavailableReply(reason));
            }
            Err(_) => None,
        },
        _ => None,
    };
    let edit = match outcome {
        Err(_) => Edited::Message(FAILED),
        Ok(status) if !status.success() => Edited::Same,
        Ok(_) => saved.map_or(Edited::Message(FAILED), |got| changed(piece, &original, &got, &path)),
    };
    if matches!(edit, Edited::Same | Edited::Message(_)) {
        let _ = tokio::fs::remove_file(&path).await;
    }
    Ok(edit)
}
fn changed(piece: &Piece, original: &[u8], got: &[u8], path: &Path) -> Edited {
    if got == original || got.iter().all(u8::is_ascii_whitespace) { return Edited::Same; }
    let Ok(text) = std::str::from_utf8(got) else {
        return match piece {
            Piece::Reply => Edited::RejectedReply("Save your reply as UTF-8 text.", path.to_owned()),
            Piece::Note { .. } => Edited::Same,
            Piece::Finding(_) => Edited::Message(SHAPE),
        };
    };
    match (piece, text.split_once("\n\n")) {
        (Piece::Note { .. } | Piece::Reply, _) => Edited::Note(text.to_string(), path.to_path_buf()),
        (_, Some((title, body))) if !title.is_empty() => Edited::Finding(title.to_string(), body.to_string(), path.to_path_buf()),
        _ => Edited::Message(SHAPE),
    }
}
fn named(cache: &Path, piece: &Piece, file_seq: &mut u64) -> Option<PathBuf> {
    let name = match piece {
        Piece::Reply => "thread-reply".into(),
        Piece::Finding(finding) => finding.id.clone(),
        Piece::Note { draft_id, index, .. } => format!("note-{draft_id}-{index}"),
    };
    let bad = name.is_empty() || name == "." || name == ".." || name.contains(['/', '\\']);
    let n = *file_seq;
    *file_seq = n.saturating_add(1);
    let id = std::process::id();
    (!bad).then(|| cache.join(format!("{name}-{id}-{n}")))
}
fn bytes(piece: &Piece) -> Vec<u8> {
    match piece {
        Piece::Finding(finding) => format!("{}\n\n{}", finding.title, finding.body).into_bytes(),
        Piece::Note { text, .. } => text.as_bytes().to_vec(),
        Piece::Reply => Vec::new(),
    }
}
async fn write_private(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() { create_private_dir_async(parent.to_path_buf()).await?; }
    let mut file = tokio::fs::OpenOptions::new().write(true).create_new(true).mode(0o700).open(path).await?;
    file.write_all(bytes).await?;
    file.flush().await
}
pub struct Hold;
impl Hold { pub fn suspend() -> Self { ratatui::restore(); Self } }
impl Drop for Hold {
    fn drop(&mut self) {
        let _ = ratatui::crossterm::terminal::enable_raw_mode();
        let _ = ratatui::crossterm::execute!(stdout(), ratatui::crossterm::terminal::EnterAlternateScreen);
    }
}
}
pub(super) use body::{Edited, Hold, Piece, run};
