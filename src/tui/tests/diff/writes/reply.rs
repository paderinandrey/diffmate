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
