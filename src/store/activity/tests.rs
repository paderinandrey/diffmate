mod lifecycle;
mod outcomes;
use super::Kind;
use crate::app::ProcessInfo;
use crate::paths::Paths;
use crate::store::{Store, poll::SeenRequest};
use tempfile::TempDir;

async fn open() -> (TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&Paths::from_home(dir.path())).await.unwrap();
    (dir, store)
}

fn seen() -> SeenRequest {
    SeenRequest {
        own_author: None,
        pr: crate::pr_url::parse("https://github.com/acme/demo/pull/42").unwrap(),
        is_draft: false,
        head_sha: Some("a".repeat(40)),
    }
}

fn process() -> ProcessInfo {
    ProcessInfo {
        pid: 2,
        started_at_ms: 11,
    }
}

#[tokio::test]
async fn request_and_queue_are_recorded_once_across_duplicate_observations() {
    let (_tmp, store) = open().await;
    for now in [100, 150] {
        store
            .apply_poll(vec![seen()], vec![], now, 60, &process())
            .await
            .unwrap();
    }
    let view = store.activity().await.unwrap();
    let stages: Vec<_> = view.events.iter().map(|e| e.kind).collect();
    assert_eq!(stages, [Kind::Queued, Kind::Requested]);
    assert_eq!(view.events[1].label, "acme/demo#42");
    assert_eq!(view.events[0].at, 100);
    assert_eq!(view.success, Some((150, 1)));
    assert!(view.error.is_none());
}

#[tokio::test]
async fn an_empty_success_clears_a_failed_poll_without_inventing_a_review() {
    let (_tmp, store) = open().await;
    assert!(store.activity().await.unwrap().success.is_none());
    store
        .apply_poll(vec![], vec![], 10, 1, &process())
        .await
        .unwrap();
    let error = crate::error::Error::Command {
        program: "gh",
        args: "search prs".into(),
        detail: "private response".into(),
    };
    store.record_poll_error(&error, 20).await.unwrap();
    let failed = store.activity().await.unwrap();
    assert_eq!(failed.success, Some((10, 0)));
    let (at, reason) = failed.error.unwrap();
    assert_eq!(at, 20);
    assert!(!reason.contains("private"));
    store
        .apply_poll(vec![], vec![], 30, 1, &process())
        .await
        .unwrap();
    let view = store.activity().await.unwrap();
    assert_eq!(view.success, Some((30, 0)));
    assert!(view.error.is_none());
    assert!(view.events.is_empty());
}
