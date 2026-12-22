mod lifecycle;
use super::{admission::attempt_with, gh::FakeGh};
use crate::store::{activity::Kind, now_ms, records::JobOrigin};
use tokio::time::Instant;

#[tokio::test(start_paused = true)]
async fn timeout_before_agent_requeues_pr_and_login_lookups_without_a_run() {
    for operation in ["pr view", "api user"] {
        let owned = operation == "api user";
        let gh = FakeGh {
            stall: Some(operation),
            ..FakeGh::default()
        };
        let start = Instant::now();
        let before = now_ms();
        let (result, s, git, _tmp) = attempt_with(gh, owned.then_some("owner"), owned).await;
        assert_eq!(start.elapsed(), crate::gh::READ_TIMEOUT);
        assert!(git.0.lock().unwrap().is_empty());
        let job = s.stored_result(1).await.unwrap();
        assert_eq!(job.state, "queued");
        assert!(job.run.is_none());
        let retry = s.job_retry_state(1).await.unwrap().1;
        assert_eq!((retry.retry_count, retry.max_retries), (1, Some(2)));
        let due = s.earliest_next_attempt().await.unwrap().unwrap();
        assert!((before + 60_000..=now_ms() + 60_000).contains(&due));
        assert!(s.next_runnable_job(due - 1).await.unwrap().is_none());
        assert_eq!(
            s.next_runnable_job(due).await.unwrap().unwrap().job.job_id,
            1
        );
        assert!(crate::notify::decide(JobOrigin::Automatic, &result, "o/r#1").is_none());
        let log = s.activity().await.unwrap();
        let event = &log.events[0];
        assert_eq!(event.kind, Kind::Retry);
        assert!(
            event.detail.contains(operation) && event.detail.contains("retry at"),
            "{event:?}"
        );
    }
}
