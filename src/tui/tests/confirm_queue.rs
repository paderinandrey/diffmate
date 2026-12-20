use super::fake::Fake;
use super::fixture::{self, cell, open_session};
use super::publish::paths;
use super::queue::{key, open};
use crate::config::Settings;
use crate::git::GitCli;
use crate::procenv::InheritedEnv;
use crate::store::Store;
use ratatui::crossterm::event::KeyCode;

async fn moved(store: &Store, seen: &str) {
    fixture::plant(store, "pending", "needs_confirmation").await;
    let seen = seen.to_string();
    store
        .call(move |conn| conn.execute("UPDATE jobs SET head_sha = ?1 WHERE id = 2", [seen]))
        .await
        .unwrap();
}

#[tokio::test]
async fn a_reopened_confirmation_identifies_the_review_and_ages_the_observation() {
    let (tmp, store) = open().await;
    moved(&store, &"b".repeat(40)).await;
    let checked = crate::store::now_ms() - 3_700_000;
    store
        .call(move |conn| {
            conn.execute(
                "UPDATE runs SET warnings = json_array(?1)",
                [crate::context::DIFF_TRUNCATED],
            )?;
            conn.execute("UPDATE jobs SET updated_at = ?1 WHERE id = 2", [checked])
        })
        .await
        .unwrap();
    let session = fixture::serve(&store, &paths(&tmp)).await;
    let prompt = &session.confirm_modal().unwrap().prompt;
    for part in [
        "o/r#1",
        "COMMENT",
        &super::queue::HEAD[..12],
        "bbbbbbbbbbbb",
        "checked 1h ago",
        "diff.patch was truncated",
    ] {
        assert!(prompt.contains(part), "{part} missing from {prompt}");
    }
}

#[tokio::test]
async fn send_anyway_from_the_queue_resumes_the_publication() {
    let seen = "b".repeat(40);
    let (tmp, store) = open().await;
    moved(&store, &seen).await;
    let paths = paths(&tmp);
    let mut session = open_session(&store, &paths.lock()).await;
    let gh = Fake::new(&seen);
    let git = GitCli::new(&InheritedEnv::from_pairs(Vec::new()));
    let settings = Settings::default();
    let mode = fixture::mode(&gh, &git, &paths, &settings);
    super::super::service(&mut session, &store, &mode)
        .await
        .unwrap();
    assert!(session.draft_id().is_none());
    assert!(session.confirming());
    session.highlight_confirm(false);
    super::super::apply(&mut session, &store, &mode, key(KeyCode::Enter), None)
        .await
        .unwrap();
    assert_ne!(session.notice(), Some("the open draft changed"));
    assert_eq!(
        cell(&store, "SELECT state FROM publications").await,
        "submitted"
    );
    assert_eq!(gh.seen().len(), 1);
}

#[tokio::test]
async fn queue_reconfirms_an_older_draft_selected_by_the_returning_head() {
    let (tmp, store) = open().await;
    super::queue::seed(&store, 1).await;
    store.call(|conn| conn.execute_batch(
        "UPDATE findings SET decision = 'kept';
         INSERT INTO jobs (id, kind, target_id, state, enqueued_by_pid, enqueued_by_started_at, created_at, updated_at)
         VALUES (2, 'review', 1, 'succeeded', 1, 0, 2, 2);
         INSERT INTO runs (id, target_id, job_id, state, result, head_sha, merge_base_sha, base_tip_sha, base_ref, created_at)
         VALUES (2, 1, 2, 'succeeded', 'no_findings', 'second', 'base', 'base', 'main', 2);
         INSERT INTO drafts (id, run_id, original_output, created_at) VALUES (2, 2, '{}', 2);
         UPDATE jobs SET result_run_id = 2 WHERE id = 2;"
    )).await.unwrap();
    let draft = store.displayed_draft(1).await;
    assert_eq!(draft.id, 1);
    let paths = paths(&tmp);
    let process = open_session(&store, &paths.lock()).await.process_info();
    let job = store
        .confirm_publication(draft, "COMMENT", super::queue::HEAD, &process)
        .await
        .unwrap();
    store.start_job(job).await.unwrap();
    store.mark_needs_confirmation(job, "third").await.unwrap();
    let mut session = fixture::serve(&store, &paths).await;
    let gh = Fake::new("third");
    let git = GitCli::new(&InheritedEnv::from_pairs(Vec::new()));
    let settings = Settings::default();
    let mode = fixture::mode(&gh, &git, &paths, &settings);
    assert!(session.draft_id().is_none());
    assert!(session.confirming());
    session.highlight_confirm(false);
    super::super::apply(&mut session, &store, &mode, key(KeyCode::Enter), None)
        .await
        .unwrap();
    assert_eq!(
        cell(&store, "SELECT state FROM publications").await,
        "submitted"
    );
    assert_eq!(gh.seen().len(), 1);
    assert_eq!(gh.seen()[0].commit_id, super::queue::HEAD);
    assert_eq!(gh.seen()[0].comments.len(), 1);
}

#[tokio::test]
async fn a_newer_queue_draft_refuses_the_old_confirmation() {
    let seen = "b".repeat(40);
    let (tmp, store) = open().await;
    moved(&store, &seen).await;
    let paths = paths(&tmp);
    let mut session = open_session(&store, &paths.lock()).await;
    let gh = Fake::new(&seen);
    let git = GitCli::new(&InheritedEnv::from_pairs(Vec::new()));
    let settings = Settings::default();
    let mode = fixture::mode(&gh, &git, &paths, &settings);
    super::super::service(&mut session, &store, &mode)
        .await
        .unwrap();
    let head = "c".repeat(40);
    let recorded = head.clone();
    store
        .call(move |conn| {
            conn.execute_batch(&format!(
                "INSERT INTO jobs (id, kind, target_id, state, enqueued_by_pid, enqueued_by_started_at, created_at, updated_at) VALUES (3, 'review', 1, 'succeeded', 1, 0, 3, 3);
                 INSERT INTO runs (id, target_id, job_id, state, result, head_sha, merge_base_sha, base_tip_sha, base_ref, created_at) VALUES (2, 1, 3, 'succeeded', 'no_findings', '{recorded}', 'base', 'base', 'main', 1);
                 INSERT INTO drafts (id, run_id, original_output, created_at) VALUES (2, 2, '{{}}', 1);"
            ))
        })
        .await
        .unwrap();
    session.highlight_confirm(false);
    super::super::apply(&mut session, &store, &mode, key(KeyCode::Enter), None)
        .await
        .unwrap();
    assert_eq!(session.notice(), Some("the open draft changed"));
    assert_eq!(
        cell(&store, "SELECT state FROM jobs WHERE id = 2").await,
        "needs_confirmation"
    );
    assert_eq!(gh.seen().len(), 0);
    super::super::service(&mut session, &store, &mode)
        .await
        .unwrap();
    assert!(session.confirming());
    super::super::apply(&mut session, &store, &mode, key(KeyCode::Enter), None)
        .await
        .unwrap();
    assert_eq!(
        cell(&store, "SELECT state FROM jobs WHERE id = 2").await,
        "cancelled"
    );
    assert_eq!(
        cell(&store, "SELECT state FROM publications").await,
        "abandoned"
    );
    let process = session.process_info();
    store
        .confirm_publication(store.displayed_draft(1).await, "COMMENT", &head, &process)
        .await
        .unwrap();
}

#[tokio::test]
async fn a_concurrent_reconfirmation_or_head_change_is_not_an_error_or_an_authorization() {
    for safe in [true, false] {
        for next in ["queued", "needs_confirmation"] {
            let (tmp, store) = open().await;
            moved(&store, super::queue::HEAD).await;
            let paths = paths(&tmp);
            let mut session = open_session(&store, &paths.lock()).await;
            let gh = super::fake::Fake::new(super::queue::HEAD);
            let git =
                crate::git::GitCli::new(&crate::procenv::InheritedEnv::from_pairs(Vec::new()));
            let settings = crate::config::Settings::default();
            let mode = fixture::mode(&gh, &git, &paths, &settings);
            super::super::follow::refresh(&mut session, &store)
                .await
                .unwrap();
            assert_eq!(
                store
                    .reconfirm(fixture::PUB, super::queue::HEAD, None)
                    .await
                    .unwrap(),
                crate::store::publish::Reconfirmed::Queued
            );
            if next == "needs_confirmation" {
                store
                    .mark_needs_confirmation(2, "other head")
                    .await
                    .unwrap();
            }
            session.highlight_confirm(safe);
            super::super::apply(&mut session, &store, &mode, key(KeyCode::Enter), None)
                .await
                .unwrap();
            assert_eq!(
                cell(&store, "SELECT state FROM jobs WHERE kind='publish'").await,
                next
            );
            assert_eq!(
                cell(&store, "SELECT state FROM publications").await,
                "pending"
            );
            assert!(session.notice().unwrap().contains("already handled"));
            assert_eq!(gh.seen(), []);
        }
    }
}
