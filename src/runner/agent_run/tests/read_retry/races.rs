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

#[tokio::test(start_paused = true)]
async fn stored_stop_takes_precedence_over_a_read_failure() {
    use crate::cancel::StopReason::{Shutdown, UserCancel};
    use crate::runner::JobEnd;
    for reason in [UserCancel, Shutdown] {
        let f = Fixture::new(JobOrigin::Automatic).await;
        let id = f.job.job_id;
        let first = failed(&f, JobOrigin::Automatic, "HTTP 503", 2).await;
        assert!(matches!(first, ReviewResult::ReadRetry { .. }));
        f.store.start_job(id).await.unwrap().unwrap();
        assert!(f.store.set_stop_reason(id, reason).await.unwrap());
        let err = Error::Command {
            program: "gh",
            args: "api user".into(),
            detail: "timed out after 5s".into(),
        };
        let result = handle(&f.store, &f.job, JobOrigin::Automatic, 2, err).await;
        let state = f.store.job_retry_state(id).await.unwrap().1;
        assert_eq!((state.retry_count, state.max_retries), (1, Some(2)));
        let event = &f.store.activity().await.unwrap().events[0];
        assert!(!event.detail.contains("gh api user"));
        let runnable = f.store.next_runnable_job(i64::MAX).await.unwrap();
        if reason == UserCancel {
            assert!(matches!(
                result,
                ReviewResult::Cancelled {
                    run_id: None,
                    job_end: JobEnd::Failed
                }
            ));
            assert!(runnable.is_none());
            assert_eq!(f.store.stop_reason(id).await.unwrap(), Some(UserCancel));
            assert_eq!(
                f.store.job_failure_reason(id).await.unwrap().as_deref(),
                Some("interrupted: user_cancel")
            );
        } else {
            assert!(matches!(
                result,
                ReviewResult::Cancelled {
                    run_id: None,
                    job_end: JobEnd::Requeued {
                        next_attempt_at: None,
                        ..
                    },
                }
            ));
            assert!(runnable.is_some());
            assert_eq!(f.store.earliest_next_attempt().await.unwrap(), None);
            assert!(crate::notify::decide(JobOrigin::Automatic, &result, "o/r#1").is_none());
        }
    }
}
