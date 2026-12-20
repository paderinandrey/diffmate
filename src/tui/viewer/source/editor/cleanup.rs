use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

pub(super) struct Temporary(Option<PathBuf>);

impl Temporary {
    pub async fn create(path: &Path) -> std::io::Result<(tokio::fs::File, Self)> {
        let path = path.to_owned();
        let (send, receive) = tokio::sync::oneshot::channel();
        tokio::task::spawn_blocking(move || {
            let result = std::fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .mode(0o400)
                .open(&path)
                .map(|file| (tokio::fs::File::from_std(file), Self(Some(path))));
            if let Err(Ok((_file, mut guard))) = send.send(result)
                && let Some(path) = guard.0.take()
            {
                let _ = std::fs::remove_file(path);
            }
        });
        receive.await.map_err(std::io::Error::other)?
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

#[cfg(test)]
mod tests {
    use super::Temporary;

    #[test]
    fn cancelled_open_does_not_leave_an_editor_copy() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("source.rs");
        let rt = tokio::runtime::Builder::new_current_thread()
            .max_blocking_threads(1)
            .build()
            .unwrap();
        rt.block_on(async {
            let (release, gate) = tokio::sync::oneshot::channel::<()>();
            let worker = tokio::task::spawn_blocking(move || gate.blocking_recv());
            tokio::select! {
                biased;
                _ = Temporary::create(&path) => panic!("open completed while worker was occupied"),
                () = std::future::ready(()) => {}
            }
            release.send(()).unwrap();
            worker.await.unwrap().unwrap();
        });
        drop(rt);
        assert!(!path.exists());
    }

    #[tokio::test]
    async fn failed_open_leaves_existing_files_alone() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("source.rs");
        tokio::fs::write(&path, b"existing").await.unwrap();
        assert!(Temporary::create(&path).await.is_err());
        assert_eq!(tokio::fs::read(&path).await.unwrap(), b"existing");
    }
}
