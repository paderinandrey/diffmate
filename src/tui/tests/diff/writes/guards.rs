use super::*;

#[tokio::test]
async fn stale_draft_before_enqueue_or_claim_cannot_send() {
    let (_tmp, store, gh) = setup().await;
    assert!(
        store
            .queue_thread_action(1, request(&gh, Action::Resolve))
            .await
            .unwrap()
            .is_some()
    );
    store.set_known_head(1, "changed").await.unwrap();
    assert_eq!(run(&store, &gh).await, "failed");
    assert!(
        store
            .queue_thread_action(
                1,
                Request {
                    thread: discussion(&store).await.threads.remove(0),
                    login: "me".into(),
                    action: Action::Resolve
                }
            )
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(gh.changes.lock().unwrap().len(), 0);
}

#[tokio::test]
async fn ai_selection_and_missing_ids_never_offer_github_actions() {
    let (tmp, store, gh) = setup().await;
    let mut session = fixture::open_session(&store, &paths(&tmp).lock()).await;
    let text = press(&tmp, &store, &gh, &mut session, &[Enter, Tab, Char('X')]).await;
    assert!(text.contains("Select a GitHub thread first"), "{text}");
    let text = press(&tmp, &store, &gh, &mut session, &[KeyCode::End, Char('X')]).await;
    assert!(text.contains("Missing GitHub thread ID"), "{text}");
    assert!(!session.confirming());
    assert!(!store.thread_work().await.unwrap());
}

#[tokio::test]
async fn long_preview_can_scroll_without_arming_send() {
    let (tmp, store, gh) = setup().await;
    let mut session = fixture::open_session(&store, &paths(&tmp).lock()).await;
    session.open_draft(&store).await.unwrap();
    let mut body = "review line\n".repeat(90);
    body.push_str("last reply line");
    session.confirm_thread(1, "o/r#1", HEAD, request(&gh, Action::Reply(body)));
    let text = press(
        &tmp,
        &store,
        &gh,
        &mut session,
        &[KeyCode::PageDown, KeyCode::End],
    )
    .await;
    assert!(
        text.contains("last reply line") && text.contains("[Cancel]"),
        "{text}"
    );
    press(&tmp, &store, &gh, &mut session, &[Enter]).await;
    assert!(!store.thread_work().await.unwrap());
    assert_eq!(gh.changes.lock().unwrap().len(), 0);
}

#[tokio::test]
async fn interrupted_check_is_never_treated_as_a_sent_reply() {
    let (_dir, store, gh) = setup().await;
    let job = request(&gh, Action::Reply("hello".into()));
    store.queue_thread_action(1, job).await.unwrap().unwrap();
    store.claim_thread_action().await.unwrap().unwrap();
    store.resolve_running(1, 0).await.unwrap();
    assert_eq!(
        store.thread_report(1, None).await.unwrap().unwrap().state,
        "failed"
    );
    assert!(!store.thread_work().await.unwrap());
}
