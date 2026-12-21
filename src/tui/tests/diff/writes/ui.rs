use super::*;

#[tokio::test]
async fn resolve_and_reopen_require_an_explicit_risky_choice() {
    let (tmp, store, gh) = setup().await;
    let mut session = fixture::open_session(&store, &paths(&tmp).lock()).await;
    let before = press(
        &tmp,
        &store,
        &gh,
        &mut session,
        &[Enter, Tab, Char('t'), Char('X')],
    )
    .await;
    assert!(
        before.contains("[Cancel]")
            && before.contains("Resolve on o/r#1")
            && before.contains("@alice"),
        "{before}"
    );
    press(
        &tmp,
        &store,
        &gh,
        &mut session,
        &[Enter, Char('X'), Right, Esc],
    )
    .await;
    assert_eq!(
        count(&store, "SELECT count(*) FROM thread_actions").await,
        0
    );
    let mut after = discussion(&store).await;
    after.threads[0].resolved = true;
    *gh.after_update.lock().unwrap() = Some(after);
    let text = press(&tmp, &store, &gh, &mut session, &[Char('X'), Right, Enter]).await;
    assert!(
        text.contains("Resolve confirmed") && text.contains("GitHub RIGHT  Resolved"),
        "{text}"
    );
    let mut live = discussion(&store).await;
    live.threads[0].resolved = true;
    *gh.discussion.lock().unwrap() = Some(live);
    *gh.after_update.lock().unwrap() = Some(discussion(&store).await);
    let text = press(&tmp, &store, &gh, &mut session, &[Char('X'), Right, Enter]).await;
    assert!(
        text.contains("Reopen confirmed") && text.contains("GitHub RIGHT  Unresolved"),
        "{text}"
    );
    assert_eq!(
        *gh.changes.lock().unwrap(),
        [("A".into(), Action::Resolve), ("A".into(), Action::Reopen)]
    );
    assert_eq!(count(&store, "SELECT count(*) FROM publications").await, 0);
    assert_eq!(gh.seen(), []);
}
