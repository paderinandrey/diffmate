use super::fixture::{Fix, absent_open, pr, process, seen};

#[tokio::test]
async fn own_pr_discard_stays_suppressed_but_allows_a_later_direct_request() {
    let f = Fix::open().await;
    let s = &f.store;
    let mut owned = seen(1, false, Some("a"));
    owned.own_author = Some("owner".into());
    s.apply_poll(vec![owned], vec![], 1, 1, &process())
        .await
        .unwrap();
    s.discard(&pr(1)).await.unwrap();
    s.apply_poll(
        vec![],
        vec![(pr(1), absent_open(false, Some("b")))],
        2,
        1,
        &process(),
    )
    .await
    .unwrap();
    let row = f.target(1).await.unwrap();
    assert!(!row.seen && row.tracking == "untracked");
    assert!(s.next_runnable_job(4).await.unwrap().is_none());
    assert_eq!(s.poll_targets().await.unwrap().len(), 1);
    s.apply_poll(vec![seen(1, false, Some("b"))], vec![], 5, 1, &process())
        .await
        .unwrap();
    let row = s.poll_targets().await.unwrap().remove(0);
    assert!(row.request_seen && row.own_author.is_none());
    assert!(s.next_runnable_job(6).await.unwrap().is_some());
}

#[tokio::test]
async fn own_pr_revocation_keeps_closure_observable_until_ref_cleanup() {
    use super::fixture::closed;
    use crate::store::poll::Absent;
    let f = Fix::open().await;
    let store = &f.store;
    let mut owned = seen(1, false, Some("a"));
    owned.own_author = Some("owner".into());
    store
        .apply_poll(vec![owned], vec![], 1, 1, &process())
        .await
        .unwrap();
    store
        .apply_poll(vec![], vec![(pr(1), Absent::Ineligible)], 2, 1, &process())
        .await
        .unwrap();
    let pending = store.poll_targets().await.unwrap();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].tracking, "untracked");
    assert!(!pending[0].request_seen && pending[0].own_author.is_none());
    store
        .apply_poll(
            vec![],
            vec![(pr(1), absent_open(false, Some("b")))],
            3,
            1,
            &process(),
        )
        .await
        .unwrap();
    assert!(store.next_runnable_job(i64::MAX).await.unwrap().is_none());
    assert_eq!(store.poll_targets().await.unwrap().len(), 1);
    store
        .apply_poll(vec![], vec![(pr(1), closed(None))], 4, 1, &process())
        .await
        .unwrap();
    assert!(store.poll_targets().await.unwrap().is_empty());
    assert_eq!(store.pending_ref_cleanup().await.unwrap().len(), 1);
}
