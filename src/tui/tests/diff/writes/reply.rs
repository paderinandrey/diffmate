use super::*;
#[tokio::test]
async fn editor_text_is_previewed_then_sent_only_on_confirmation() {
    use std::os::unix::fs::PermissionsExt;
    let (tmp, store, gh) = setup().await;
    let mut session = fixture::open_session(&store, &paths(&tmp).lock()).await;
    let editor = tmp.path().join("editor");
    tokio::fs::write(
        &editor,
        "#!/bin/sh\nprintf 'Thanks for checking.' > \"$1\"\n",
    )
    .await
    .unwrap();
    tokio::fs::set_permissions(&editor, std::fs::Permissions::from_mode(0o700))
        .await
        .unwrap();
    session.prepare(
        editor.to_str().map(str::to_owned),
        tmp.path().to_owned(),
        false,
    );
    let text = press(
        &tmp,
        &store,
        &gh,
        &mut session,
        &[Enter, Tab, Char('t'), Char('R')],
    )
    .await;
    assert!(
        text.contains("Your reply")
            && text.contains("Thanks for checking.")
            && text.contains("[Cancel]"),
        "{text}"
    );
    press(&tmp, &store, &gh, &mut session, &[Enter]).await;
    assert_eq!(gh.changes.lock().unwrap().len(), 0);
    let text = press(&tmp, &store, &gh, &mut session, &[Char('R'), Right, Enter]).await;
    assert!(
        text.contains("Reply confirmed") && text.contains("Refresh failed"),
        "{text}"
    );
    assert_eq!(
        *gh.changes.lock().unwrap(),
        [("A".into(), Action::Reply("Thanks for checking.".into()))]
    );
}
#[tokio::test]
async fn rejected_reply_is_recoverable_with_a_specific_error() {
    use std::os::unix::fs::PermissionsExt;
    let (tmp, store, gh) = setup().await;
    let mut session = fixture::open_session(&store, &paths(&tmp).lock()).await;
    let editor = tmp.path().join("editor");
    tokio::fs::write(
        &editor,
        "#!/bin/sh\ncat \"$(dirname \"$0\")/input\" > \"$1\"\n",
    )
    .await
    .unwrap();
    tokio::fs::set_permissions(&editor, std::fs::Permissions::from_mode(0o700))
        .await
        .unwrap();
    let cache = tmp.path().join("replies");
    session.prepare(editor.to_str().map(str::to_owned), cache.clone(), false);
    press(&tmp, &store, &gh, &mut session, &[Enter, Tab, Char('t')]).await;
    for (bytes, reason) in [
        (vec![0xff], "UTF-8"),
        (vec![b'a'; 65537], "64 KiB"),
        (b"x\x1by".to_vec(), "control"),
    ] {
        let input = tmp.path().join("input");
        tokio::fs::write(&input, &bytes).await.unwrap();
        press(&tmp, &store, &gh, &mut session, &[Char('R')]).await;
        let notice = session.notice().unwrap();
        assert!(
            notice.contains(reason) && !notice.contains("title"),
            "{notice}"
        );
        let (_, file) = notice.split_once("Saved at ").unwrap();
        assert!(std::path::Path::new(file).starts_with(&cache));
        assert_eq!(tokio::fs::read(file).await.unwrap(), bytes);
        assert!(!session.confirming());
        press(&tmp, &store, &gh, &mut session, &[Esc]).await;
    }
    assert_eq!(
        count(&store, "SELECT count(*) FROM thread_actions").await,
        0
    );
}
#[tokio::test]
async fn long_recovery_paths_remain_scrollable_and_missing_files_are_reported() {
    use std::os::unix::fs::PermissionsExt;
    let (tmp, store, gh) = setup().await;
    let mut session = fixture::open_session(&store, &paths(&tmp).lock()).await;
    let editor = tmp.path().join("editor");
    tokio::fs::write(&editor, "#!/bin/sh\nprintf '\\377' > \"$1\"\n")
        .await
        .unwrap();
    tokio::fs::set_permissions(&editor, std::fs::Permissions::from_mode(0o700))
        .await
        .unwrap();
    let cache = tmp.path().join("very-long-address".repeat(10));
    session.prepare(editor.to_str().map(str::to_owned), cache, false);
    press(
        &tmp,
        &store,
        &gh,
        &mut session,
        &[Enter, Tab, Char('t'), Char('R')],
    )
    .await;
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(40, 5)).unwrap();
    tui::draw_scripted(&mut term, &mut session);
    assert!(term.backend().to_string().contains("UTF-8"));
    session.navigate(key(KeyCode::End)).unwrap();
    tui::draw_scripted(&mut term, &mut session);
    let last = term.backend().to_string();
    let shown = last
        .lines()
        .skip(1)
        .take(3)
        .map(|s| s.trim_matches('"').trim_end())
        .collect::<String>();
    let name = format!("thread-reply-{}-0", std::process::id());
    assert!(
        shown.ends_with(&name) && last.contains("Esc back"),
        "{last}"
    );
    session.navigate(key(Esc)).unwrap();
    tokio::fs::write(&editor, "#!/bin/sh\n/bin/rm -- \"$1\"\n")
        .await
        .unwrap();
    press(&tmp, &store, &gh, &mut session, &[Char('R')]).await;
    let notice = session.notice().unwrap();
    assert!(
        notice.contains("removed") && !notice.contains("Saved at"),
        "{notice}"
    );
    assert!(session.panel.is_none());
    assert_eq!(
        count(&store, "SELECT count(*) FROM thread_actions").await,
        0
    );
}
