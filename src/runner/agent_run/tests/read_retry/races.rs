use super::{Error, Fixture, JobOrigin, ReviewResult, failed, handle, watch};
use crate::store::now_ms;

#[tokio::test(start_paused = true)]
async fn a_discard_during_a_slow_read_wins_over_the_retry() {
    let f = Fixture::new(JobOrigin::Automatic).await;
    f.store.start_job(f.job.job_id).await.unwrap();
    f.store.discard(&f.pr).await.unwrap();
    let err = Error::Command {
        program: "gh",
        args: "pr view".into(),
        detail: "read timed out".into(),
    };
    let result = handle(&f.store, &f.job, JobOrigin::Automatic, 2, err).await;
    assert!(matches!(result, ReviewResult::JobCancelled { .. }));
    assert!(f.store.next_runnable_job(i64::MAX).await.unwrap().is_none());
    assert!(crate::notify::decide(JobOrigin::Automatic, &result, "o/r#1").is_none());
}

#[tokio::test(start_paused = true)]
async fn timeout_and_later_read_failure_share_a_persisted_budget() {
    let f = Fixture::new(JobOrigin::Automatic).await;
    let (_tx, cancel) = watch::channel(false);
    let initial = f.run(&cancel).await;
    assert!(matches!(initial, ReviewResult::RunFailed { .. }));
    let second = failed(&f, JobOrigin::Automatic, "HTTP 503", 20).await;
    assert!(matches!(second, ReviewResult::ReadRetry { .. }));
    let state = f.store.job_retry_state(f.job.job_id).await.unwrap().1;
    assert_eq!((state.retry_count, state.max_retries), (2, Some(2)));
    let final_result = failed(&f, JobOrigin::Automatic, "HTTP 503", 20).await;
    assert!(matches!(final_result, ReviewResult::JobFailed { .. }));
    let log = f.store.activity().await.unwrap();
    assert!(log.events[0].detail.contains("gh pr view"), "{log:?}");
    assert!(log.events[0].at <= now_ms());
    assert!(f.store.next_runnable_job(i64::MAX).await.unwrap().is_none());
}
