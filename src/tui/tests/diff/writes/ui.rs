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
#[tokio::test]
async fn first_observed_success_refreshes_the_thread_once() {
    let (tmp, store, gh) = setup().await;
    let mut session = fixture::open_session(&store, &paths(&tmp).lock()).await;
    session.open_draft(&store).await.unwrap();
    let action = request(&gh, Action::Resolve);
    store.queue_thread_action(1, action).await.unwrap().unwrap();
    let mut fresh = discussion(&store).await;
    fresh.threads[0].resolved = true;
    *gh.after_update.lock().unwrap() = Some(fresh);
    assert_eq!(run(&store, &gh).await, "succeeded");
    let text = press(&tmp, &store, &gh, &mut session, &[Tab]).await;
    assert!(text.contains("GitHub RIGHT  Resolved"), "{text}");
    *gh.discussion.lock().unwrap() = Some(discussion(&store).await);
    press(&tmp, &store, &gh, &mut session, &[Char('v')]).await;
    assert!(gh.discussion.lock().unwrap().is_some());
}

#[tokio::test]
async fn history_preserves_unknown_results_across_actions_and_replacement_drafts() {
    let (tmp, store, gh) = setup().await;
    let queue =
        || store.queue_thread_action(1, request(&gh, Action::Reply("private reply".into())));
    let first = queue().await.unwrap().unwrap();
    store
        .change_action(first, "queued", "unknown", "Check GitHub first".into())
        .await
        .unwrap();
    let next = queue().await.unwrap().unwrap();
    store
        .change_action(next, "queued", "failed", "Access denied".into())
        .await
        .unwrap();
    store.call(|db|db.execute_batch("INSERT INTO jobs (id,kind,target_id,state,enqueued_by_pid,enqueued_by_started_at,created_at,updated_at)
        VALUES (2,'review',1,'succeeded',1,0,0,0);
        INSERT INTO runs (id,target_id,job_id,state,result,head_sha,merge_base_sha,base_tip_sha,base_ref,created_at)
        SELECT 2,1,2,'succeeded','no_findings',head_sha,merge_base_sha,base_tip_sha,base_ref,1 FROM runs WHERE id=1;
        INSERT INTO drafts (id,run_id,original_output,created_at) VALUES (2,2,'{}',1);")).await.unwrap();
    let mut session = fixture::open_session(&store, &paths(&tmp).lock()).await;
    let text = press(
        &tmp,
        &store,
        &gh,
        &mut session,
        &[Enter, Char('H'), Char('a')],
    )
    .await;
    assert_eq!(session.draft_id(), Some(2));
    for part in [
        "Thread actions",
        "Check GitHub first",
        "Access denied",
        "unknown",
        "#1",
        "#2",
        "src/a.rs",
    ] {
        assert!(text.contains(part), "{part} missing: {text}");
    }
    assert!(!text.contains("private reply"));
    assert_eq!(count(&store, "SELECT count(*) FROM publications").await, 0);
}
