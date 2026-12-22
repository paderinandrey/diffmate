mod races;
use super::{Duration, FakeAgent, Fixture, JobOrigin, ReviewResult, watch};
use crate::{
    error::Error,
    runner::read_retry::handle,
    store::{Store, activity::Kind, now_ms},
};

async fn failed(f: &Fixture, origin: JobOrigin, detail: &str, limit: u32) -> ReviewResult {
    f.store.start_job(f.job.job_id).await.unwrap().unwrap();
    let error = Error::Command {
        program: "gh",
        args: "pr view https://github.com/o/r/pull/1 --json number".into(),
        detail: detail.into(),
    };
    handle(&f.store, &f.job, origin, limit, error).await
}

#[tokio::test(start_paused = true)]
async fn budget_survives_restart_and_notifies_only_at_exhaustion() {
    let mut f = Fixture::new(JobOrigin::Automatic).await;
    for (number, limit, delay) in [(1, 2, 60_000), (2, 0, 300_000)] {
        let now = now_ms();
        let result = failed(&f, JobOrigin::Automatic, "HTTP 503", limit).await;
        assert!(matches!(result, ReviewResult::ReadRetry { .. }));
        assert!(crate::notify::decide(JobOrigin::Automatic, &result, "o/r#1").is_none());
        f.store = Store::open(&f.paths).await.unwrap();
        let (_, state) = f.store.job_retry_state(f.job.job_id).await.unwrap();
        assert_eq!((state.retry_count, state.max_retries), (number, Some(2)));
        let due = f.store.earliest_next_attempt().await.unwrap().unwrap();
        assert!((now + delay..=now_ms() + delay).contains(&due));
        assert!(f.store.next_runnable_job(due - 1).await.unwrap().is_none());
        assert!(f.store.next_runnable_job(due).await.unwrap().is_some());
    }
    let final_result = failed(&f, JobOrigin::Automatic, "connection reset by peer", 9).await;
    assert!(
        matches!(&final_result, ReviewResult::JobFailed { reason } if reason.contains("2 of 2 used"))
    );
    let stored: (i64, i64) = f
        .store
        .call(|db| {
            db.query_row(
                "SELECT count(*) FILTER (WHERE kind = 'retry' AND due IS NOT NULL),
                count(*) FILTER (WHERE kind = 'failed' AND due IS NULL)
         FROM activity WHERE read_failure = 'pr_network' AND run_id IS NULL",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
        })
        .await
        .unwrap();
    assert_eq!(stored, (2, 1));
    assert!(crate::notify::decide(JobOrigin::Automatic, &final_result, "o/r#1").is_some());
    assert!(f.store.next_runnable_job(i64::MAX).await.unwrap().is_none());
    assert_eq!(
        f.store.activity().await.unwrap().events[0].kind,
        Kind::Failed
    );
}

#[tokio::test(start_paused = true)]
async fn recovered_lookup_delivers_exactly_one_draft() {
    let mut f = Fixture::new(JobOrigin::Automatic).await;
    let result = failed(&f, JobOrigin::Automatic, "HTTP 429 private response", 1).await;
    assert!(matches!(result, ReviewResult::ReadRetry { .. }));
    let log = f.store.activity().await.unwrap();
    assert!(!format!("{log:?}").contains("private response"));
    f.deps.agent = FakeAgent::FinishAfter(Duration::from_secs(1));
    let (_tx, cancel) = watch::channel(false);
    assert!(matches!(
        f.run(&cancel).await,
        ReviewResult::Succeeded { .. }
    ));
    let sql = "SELECT (SELECT count(*) FROM jobs), (SELECT count(*) FROM runs),
                      (SELECT count(*) FROM drafts)";
    let counts: (i64, i64, i64) = f
        .store
        .call(move |db| db.query_row(sql, [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))))
        .await
        .unwrap();
    assert_eq!(counts, (1, 1, 1));
}

#[tokio::test(start_paused = true)]
async fn no_retry_for_manual_auth_or_zero_budget() {
    use JobOrigin::{Automatic, Manual};
    for (origin, detail, limit) in [
        (Manual, "timed out after 5s", 2),
        (Automatic, "HTTP 401", 2),
        (Automatic, "HTTP 503", 0),
    ] {
        let f = Fixture::new(origin).await;
        let result = failed(&f, origin, detail, limit).await;
        assert!(matches!(result, ReviewResult::JobFailed { .. }));
        assert!(f.store.next_runnable_job(i64::MAX).await.unwrap().is_none());
    }
}
