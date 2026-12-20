use super::{key, open};
use crate::git::{Git, GitCli, viewer_sample};
use crate::procenv::InheritedEnv;
use crate::tui::{
    model::Session,
    spawn::{Editor, ExitFuture},
    tests::{fake::Fake, fixture::mode, publish::paths, queue::seed},
};
use ratatui::crossterm::event::KeyCode::{Char, Tab};
use std::{
    os::unix::{fs::PermissionsExt, process::ExitStatusExt},
    path::Path,
    process::ExitStatus,
    sync::{Arc, Mutex},
};

struct Capture(Arc<Mutex<Vec<String>>>);

impl Editor for Capture {
    fn launch<'a>(&'a self, argv: &'a [String], path: &'a Path) -> ExitFuture<'a> {
        let calls = self.0.clone();
        Box::pin(async move {
            let content = tokio::fs::read_to_string(path).await?;
            assert!(content.contains("new value"));
            assert_eq!(
                tokio::fs::metadata(path).await?.permissions().mode() & 0o777,
                0o400
            );
            assert!(argv.contains(&"+21".into()));
            calls.lock().unwrap().push(path.display().to_string());
            Ok(ExitStatus::from_raw(0))
        })
    }
}

#[tokio::test]
async fn context_and_editor_read_only_the_pinned_blobs() {
    let (tmp, store) = open().await;
    seed(&store, 1).await;
    let paths = paths(&tmp);
    let repo = paths.repo_dir("o", "r");
    let dir = repo.clone();
    let (base, head) = tokio::task::spawn_blocking(move || viewer_sample(&dir))
        .await
        .unwrap();
    let git = GitCli::new(&InheritedEnv::capture());
    let bytes = git.diff(&repo, &base, &head).await.unwrap();
    let current = head.clone();
    store
        .call(move |db| {
            db.execute(
                "UPDATE runs SET head_sha=?1,merge_base_sha=?2",
                [current, base],
            )?;
            db.execute("UPDATE drafts SET review_patch=?1", [bytes])?;
            db.execute("UPDATE findings SET path='a[1].txt',line=21", [])
        })
        .await
        .unwrap();
    let mut session = Session::load(&store).await.unwrap();
    session.prepare(Some("vim".into()), paths.cache_dir().to_owned(), false);
    let calls = Arc::new(Mutex::new(Vec::new()));
    session.use_editor(Box::new(Capture(calls.clone())));
    session.open_draft(&store).await.unwrap();
    session.navigate(key(Tab)).unwrap();
    let gh = Fake::new(&head);
    let settings = crate::config::Settings::default();
    let mode = mode(&gh, &git, &paths, &settings);
    for code in [' ', 'O'] {
        crate::tui::apply(&mut session, &store, &mode, key(Char(code)), None)
            .await
            .unwrap();
        assert_eq!(session.notice(), None);
    }
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(90, 32)).unwrap();
    session
        .navigate(key(ratatui::crossterm::event::KeyCode::Home))
        .unwrap();
    crate::tui::draw_scripted(&mut terminal, &mut session);
    let frame = terminal.backend().to_string();
    assert!(
        frame.contains("start") && frame.contains("+context"),
        "{frame}"
    );
    let file = calls.lock().unwrap().pop().unwrap();
    assert!(!tokio::fs::try_exists(file).await.unwrap());
}
