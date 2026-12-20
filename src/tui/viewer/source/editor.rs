use super::Location;
use super::args::args;
use crate::git::Git;
use crate::tui::{edit::Hold, spawn::Editor};
use std::path::Path;
mod cleanup;
use tokio::io::AsyncWriteExt;

const LIMIT: u64 = 2 * 1024 * 1024;

async fn read(git: &impl Git, place: &Location) -> Result<Vec<u8>, String> {
    let entry = git
        .tree_entry(&place.repo, &place.sha, &place.path)
        .await
        .map_err(|e| e.to_string())?
        .ok_or("File unavailable at this revision")?;
    if !matches!(entry.mode.as_str(), "100644" | "100755") || entry.size > LIMIT {
        return Err("Only regular source files up to 2 MiB can be opened".into());
    }
    let bytes = git
        .blob(
            &place.repo,
            &entry.oid,
            usize::try_from(entry.size).map_err(|e| e.to_string())?,
        )
        .await
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 != entry.size || bytes.contains(&0) {
        return Err("Incomplete or binary source file".into());
    }
    Ok(bytes)
}

pub(in crate::tui) async fn open(
    git: &impl Git,
    place: Location,
    editor: Option<&str>,
    cache: &Path,
    seq: u64,
    live: bool,
    launch: &dyn Editor,
) -> Result<(), String> {
    let editor = editor
        .filter(|s| !s.trim().is_empty())
        .ok_or("EDITOR is not set")?;
    let bytes = read(git, &place).await?;
    let ext = Path::new(&place.path)
        .extension()
        .and_then(|s| s.to_str())
        .filter(|s| s.len() <= 12 && s.bytes().all(|c| c.is_ascii_alphanumeric()))
        .unwrap_or("txt");
    crate::paths::create_private_dir_async(cache.to_owned())
        .await
        .map_err(|e| e.to_string())?;
    let path = cache.join(format!("source-{}-{seq}.{ext}", std::process::id()));
    let mut file = tokio::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o400)
        .open(&path)
        .await
        .map_err(|e| e.to_string())?;
    let cleanup = cleanup::Temporary::new(&path);
    let result = async {
        file.write_all(&bytes).await?;
        file.flush().await?;
        drop(file);
        let (argv, target) = args(editor, &path, place.line);
        let _guard = live.then(Hold::suspend);
        launch.launch(&argv, &target).await
    }
    .await;
    cleanup
        .remove()
        .await
        .map_err(|e| format!("Removing editor copy failed: {e}"))?;
    match result {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!("Editor exited with {status}")),
        Err(error) => Err(error.to_string()),
    }
}
