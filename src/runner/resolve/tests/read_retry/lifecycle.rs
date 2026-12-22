use super::super::{git::FakeGit, reuse::UncalledAgent};
use super::{FakeGh, attempt_with};
use crate::{
    app::ProcessInfo,
    config::Settings,
    paths::Paths,
    pr_url,
    runner::{Deps, ReviewResult, execute_review_job},
    store::{Store, now_ms, poll::SeenRequest},
};

async fn delayed() -> (Store, tempfile::TempDir) {
    let gh = FakeGh {
        stall: Some("pr view"),
        ..FakeGh::default()
    };
    let (_, store, _, dir) = attempt_with(gh, None, false).await;
    (store, dir)
}

#[tokio::test(start_paused = true)]
async fn changed_head_resets_lookup_delay_and_budget() {
    let (store, _dir) = delayed().await;
    let due = store.earliest_next_attempt().await.unwrap().unwrap();
    let process = ProcessInfo {
        pid: 1,
        started_at_ms: 0,
    };
    for head in ["polled-head", "pushed-head"] {
        let row = SeenRequest {
            pr: pr_url::parse("https://github.com/o/r/pull/1").unwrap(),
            head_sha: Some(head.into()),
            is_draft: false,
            own_author: None,
        };
        let now = now_ms();
        store
            .apply_poll(vec![row], vec![], now, 10_000, &process)
            .await
            .unwrap();
        let (_, retry) = store.job_retry_state(1).await.unwrap();
        let next = store.earliest_next_attempt().await.unwrap().unwrap();
        if head == "polled-head" {
            assert_eq!(
                (next, retry.retry_count, retry.max_retries),
                (due, 1, Some(2))
            );
        } else {
            assert_eq!(
                (next, retry.retry_count, retry.max_retries),
                (now + 10_000, 0, None)
            );
        }
    }
}

#[tokio::test(start_paused = true)]
async fn closed_or_draft_during_backoff_never_reaches_git() {
    for draft in [true, false] {
        let (store, dir) = delayed().await;
        let paths = Paths::new(dir.path().join("state"), dir.path().join("cache"));
        let queued = store.next_runnable_job(i64::MAX).await.unwrap().unwrap();
        let gh = FakeGh {
            state: if draft { "OPEN" } else { "MERGED" },
            draft,
            ..FakeGh::default()
        };
        let deps = Deps {
            gh,
            git: FakeGit::default(),
            agent: UncalledAgent,
            settings: Settings::default(),
        };
        let (_tx, cancel) = tokio::sync::watch::channel(false);
        let result =
            execute_review_job(&paths, &store, &deps, &queued.pr, &queued.job, &cancel).await;
        if draft {
            assert!(matches!(result, ReviewResult::Deferred));
        } else {
            assert!(matches!(result, ReviewResult::JobCancelled { .. }));
        }
        assert!(deps.git.0.lock().unwrap().is_empty());
        assert!(store.next_runnable_job(i64::MAX).await.unwrap().is_none());
    }
}
