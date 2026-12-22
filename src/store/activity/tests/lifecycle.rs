use super::{Kind, open, process, seen};
use crate::agent::{FailureDetail, FailureKind};
use crate::paths::Paths;
use crate::recovery::rules::JobNext;
use crate::store::{
    Store,
    jobs::EnqueuedJob,
    records::{Metrics, Revision},
};

#[tokio::test]
async fn retry_preserves_failure_and_due_time_after_a_later_attempt() {
    let (_tmp, store) = open().await;
    store
        .apply_poll(vec![seen()], vec![], 1, 1, &process())
        .await
        .unwrap();
    let job = EnqueuedJob {
        job_id: 1,
        target_id: 1,
    };
    let revision = Revision {
        head_sha: "head".into(),
        merge_base_sha: "base".into(),
        base_tip_sha: "b".into(),
        base_ref: "main".into(),
    };
    store.start_job(1).await.unwrap();
    let run = store.insert_running_run(&job, &revision).await.unwrap();
    let detail = FailureDetail {
        message: "hidden private response".into(),
        ..FailureDetail::default()
    };
    let next = JobNext::Requeue {
        retry_count: 1,
        max_retries: Some(2),
        next_attempt_at: Some(60_000),
    };
    store
        .finish_failed(
            run,
            1,
            (FailureKind::Timeout, None),
            detail,
            Metrics::default(),
            next,
        )
        .await
        .unwrap();
    store.start_job(1).await.unwrap();
    let view = store.activity().await.unwrap();
    assert_eq!(view.events[0].kind, Kind::Preparing);
    let retry = &view.events[1];
    assert_eq!(retry.kind, Kind::Retry);
    assert!(retry.detail.contains("timed out") && retry.detail.contains("00:01:00Z"));
    assert!(!format!("{view:?}").contains("hidden private response"));
    assert!(retry.reviewer.as_deref().unwrap().contains("Grok"));
}

#[tokio::test]
async fn bounded_log_survives_reopen_without_deleting_jobs() {
    let (tmp, store) = open().await;
    store.call(|conn|conn.execute_batch(
        "INSERT INTO targets(id,owner,repo,number,created_at) VALUES(1,'o','r',1,0);
         WITH RECURSIVE seq(n) AS (SELECT 1 UNION ALL SELECT n+1 FROM seq WHERE n<520)
         INSERT INTO jobs(kind,state,target_id,created_at,updated_at,enqueued_by_pid,enqueued_by_started_at)
         SELECT 'review','queued',1,n,n,1,1 FROM seq;"
    )).await.unwrap();
    drop(store);
    let reopened = Store::open(&Paths::from_home(tmp.path())).await.unwrap();
    let log = reopened.activity().await.unwrap();
    assert_eq!(log.events.len(), 500);
    assert_eq!((log.events[0].at, log.events[499].at), (520, 21));
    let jobs: i64 = reopened
        .call(|conn| conn.query_row("SELECT count(*) FROM jobs", [], |row| row.get(0)))
        .await
        .unwrap();
    assert_eq!(jobs, 520);
}
