use super::fixture::plant;
use super::queue::{HEAD, open};
use crate::store::Store;
use crate::tui::{draw_scripted, follow, model::Session};
use ratatui::{Terminal, backend::TestBackend};

async fn second_draft(store: &Store) {
    store.call(|db| db.execute_batch(
        "INSERT INTO jobs (id, kind, target_id, state, enqueued_by_pid, enqueued_by_started_at, created_at, updated_at)
         VALUES (3, 'review', 1, 'succeeded', 1, 0, 3, 3);
         INSERT INTO runs (id, target_id, job_id, state, result, head_sha, merge_base_sha, base_tip_sha, base_ref, created_at)
         VALUES (2, 1, 3, 'succeeded', 'no_findings', 'second', 'base', 'base', 'main', 3);
         INSERT INTO drafts (id, run_id, original_output, created_at) VALUES (2, 2, '{}', 3);
         UPDATE jobs SET result_run_id = 2 WHERE id = 3;"
    )).await.unwrap();
    store.set_known_head(1, "second").await.unwrap();
}

async fn queue(store: &Store) -> String {
    let mut session = Session::load(store).await.unwrap();
    follow::refresh(&mut session, store).await.unwrap();
    let mut terminal = Terminal::new(TestBackend::new(160, 16)).unwrap();
    draw_scripted(&mut terminal, &mut session);
    terminal.backend().to_string()
}

#[tokio::test]
async fn ready_follows_the_displayed_draft_even_when_the_head_returns() {
    let (_dir, store) = open().await;
    plant(&store, "submitted", "succeeded").await;
    second_draft(&store).await;
    let text = queue(&store).await;
    assert!(text.contains("Ready 1"), "{text}");
    assert!(!text.contains("submitted"), "{text}");
    assert_eq!(
        store.target_statuses().await.unwrap()[0].publication,
        "submitted"
    );
    store.set_known_head(1, HEAD).await.unwrap();
    let text = queue(&store).await;
    assert!(
        text.contains("Ready 0") && text.contains("submitted"),
        "{text}"
    );
}

#[tokio::test]
async fn an_unconfirmed_outcome_still_blocks_the_target_across_drafts() {
    let (_dir, store) = open().await;
    plant(&store, "unknown", "failed").await;
    second_draft(&store).await;
    let text = queue(&store).await;
    assert!(
        text.contains("Attention 1") && text.contains("publication: unknown"),
        "{text}"
    );
}

#[tokio::test]
async fn a_running_review_takes_priority_over_concurrent_sync() {
    let (_dir, store) = open().await;
    plant(&store, "submitted", "succeeded").await;
    store.call(|db| db.execute_batch(
        "INSERT INTO jobs (id, kind, target_id, state, enqueued_by_pid, enqueued_by_started_at, created_at, updated_at)
         VALUES (3, 'sync', 1, 'running', 1, 0, 3, 3), (4, 'review', 1, 'running', 1, 0, 4, 4);"
    )).await.unwrap();
    let text = queue(&store).await;
    assert!(
        text.contains("Reviewing") && !text.contains("Syncing"),
        "{text}"
    );
    store
        .call(|db| db.execute("UPDATE jobs SET state = 'succeeded' WHERE id = 4", []))
        .await
        .unwrap();
    let text = queue(&store).await;
    assert!(text.contains("Syncing"), "{text}");
}
