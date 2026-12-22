use super::fixture::{Fix, closed, pr, process, seen};
use crate::store::poll::{Absent, SeenRequest};

fn own(draft: bool, head: &str) -> SeenRequest {
    SeenRequest {
        own_author: Some("owner".into()),
        ..seen(1, draft, Some(head))
    }
}

#[tokio::test]
async fn draft_hold_ready_new_heads_and_discard() {
    let f = Fix::open().await;
    let store = &f.store;
    store
        .apply_poll(vec![own(true, "a")], vec![], 1, 10, &process())
        .await
        .unwrap();
    assert!(store.next_runnable_job(i64::MAX).await.unwrap().is_none());
    for (time, head) in [(2, "a"), (3, "a"), (4, "b")] {
        store
            .apply_poll(vec![own(false, head)], vec![], time, 10, &process())
            .await
            .unwrap();
    }
    assert!(store.next_runnable_job(13).await.unwrap().is_none());
    let job = store.next_runnable_job(14).await.unwrap().unwrap();
    assert_eq!(f.target(1).await.unwrap().queued_head.as_deref(), Some("b"));
    store.discard(&pr(1)).await.unwrap();
    store
        .apply_poll(vec![own(false, "c")], vec![], 20, 10, &process())
        .await
        .unwrap();
    assert_eq!(f.target(1).await.unwrap().tracking, "untracked");
    assert!(store.next_runnable_job(i64::MAX).await.unwrap().is_none());
    assert_eq!(
        store.stored_result(job.job.job_id).await.unwrap().state,
        "cancelled"
    );
}

#[tokio::test]
async fn closing_a_discarded_own_pr_schedules_cleanup_and_reopening_keeps_it_discarded() {
    let f = Fix::open().await;
    let s = &f.store;
    s.apply_poll(vec![own(false, "head")], vec![], 1, 1, &process())
        .await
        .unwrap();
    s.discard(&pr(1)).await.unwrap();
    s.apply_poll(vec![], vec![(pr(1), closed(None))], 2, 1, &process())
        .await
        .unwrap();
    assert_eq!(s.pending_ref_cleanup().await.unwrap().len(), 1);
    assert!(s.poll_targets().await.unwrap().is_empty());
    s.apply_poll(vec![own(false, "next")], vec![], 3, 1, &process())
        .await
        .unwrap();
    assert_eq!(f.target(1).await.unwrap().tracking, "untracked");
    assert!(s.next_runnable_job(i64::MAX).await.unwrap().is_none());
}

#[tokio::test]
async fn revocation_retires_own_jobs_but_direct_requests_are_independent() {
    for direct in [true, false] {
        let f = Fix::open().await;
        let s = &f.store;
        s.apply_poll(vec![own(false, "a")], vec![], 1, 1, &process())
            .await
            .unwrap();
        if direct {
            s.apply_poll(vec![seen(1, false, Some("a"))], vec![], 2, 1, &process())
                .await
                .unwrap();
        }
        s.apply_poll(vec![], vec![(pr(1), Absent::Ineligible)], 3, 1, &process())
            .await
            .unwrap();
        assert_eq!(s.next_runnable_job(4).await.unwrap().is_some(), direct);
        let target = f.target(1).await.unwrap();
        assert_eq!(target.tracking == "tracked", direct);
        assert!(
            s.poll_targets()
                .await
                .unwrap()
                .iter()
                .all(|t| t.own_author.is_none())
        );
    }
}
