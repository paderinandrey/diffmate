use std::path::{Path, PathBuf};

pub(super) struct Temporary(Option<PathBuf>);

impl Temporary {
    pub fn new(path: &Path) -> Self {
        Self(Some(path.to_owned()))
    }

    pub async fn remove(mut self) -> std::io::Result<()> {
        if let Some(path) = self.0.as_ref() {
            match tokio::fs::remove_file(path).await {
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(error),
                _ => self.0 = None,
            }
        }
        Ok(())
    }
}

impl Drop for Temporary {
    fn drop(&mut self) {
        if let Some(path) = self.0.take()
            && let Ok(runtime) = tokio::runtime::Handle::try_current()
        {
            runtime.spawn_blocking(move || std::fs::remove_file(path));
        }
    }
}
