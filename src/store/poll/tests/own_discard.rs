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
