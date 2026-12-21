use super::*;

#[tokio::test]
async fn stale_state_permissions_and_pending_reviews_all_prevent_writes() {
    for case in 0..8 {
        let (_tmp, store, gh) = setup().await;
        let mut action = request(&gh, Action::Resolve);
        match case {
            0 => change(&gh, |t| t.resolved = true),
            1 => change(&gh, |t| t.access.viewer_can_resolve = false),
            2 => change(&gh, |t| t.comments[0].body = "changed".into()),
            3 => change(&gh, |t| t.id = Some("other".into())),
            4 => gh.discussion.lock().unwrap().as_mut().unwrap().head = Some("b".repeat(40)),
            5 => gh.set_reviews(vec![crate::gh::ListedReview {
                id: "1".into(),
                state: "PENDING".into(),
                author: "me".into(),
                body: String::new(),
            }]),
            6 => action.login = "other".into(),
            _ => change(&gh, |t| t.incomplete = true),
        }
        assert!(
            store
                .queue_thread_action(1, action)
                .await
                .unwrap()
                .is_some()
        );
        assert_eq!(run(&store, &gh).await, "failed", "case {case}");
        assert_eq!(gh.changes.lock().unwrap().len(), 0);
    }
}

#[tokio::test]
async fn double_submit_and_crash_do_not_duplicate_a_reply() {
    let (_tmp, store, gh) = setup().await;
    let action = || request(&gh, Action::Reply("reviewed".into()));
    assert!(
        store
            .queue_thread_action(1, action())
            .await
            .unwrap()
            .is_some()
    );
    assert!(
        store
            .queue_thread_action(1, action())
            .await
            .unwrap()
            .is_none()
    );
    let job = store.claim_thread_action().await.unwrap().unwrap();
    assert!(store.begin_thread_send(job.id).await.unwrap());
    store.resolve_running(2, 0).await.unwrap();
    assert_eq!(
        store.thread_report(1).await.unwrap().unwrap().state,
        "unknown"
    );
    assert!(!crate::publish::serve_next(&store, &gh, 0).await.unwrap());
    assert_eq!(gh.changes.lock().unwrap().len(), 0);
}

#[tokio::test(start_paused = true)]
async fn ambiguous_response_or_timeout_does_not_retry() {
    for stall in [true, false] {
        let (_tmp, store, mut gh) = setup().await;
        gh.stall_update = stall;
        gh.post_error = Some("connection dropped");
        assert!(
            store
                .queue_thread_action(1, request(&gh, Action::Reply("one".into())))
                .await
                .unwrap()
                .is_some()
        );
        assert_eq!(run(&store, &gh).await, "unknown");
        assert!(!crate::publish::serve_next(&store, &gh, 3).await.unwrap());
        assert_eq!(gh.changes.lock().unwrap().len(), 1);
    }
}
