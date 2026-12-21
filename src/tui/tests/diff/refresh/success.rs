use super::{HEAD, answer, count, open, press, sample};
use ratatui::crossterm::event::KeyCode::{Char, Enter, Left, Tab};

#[tokio::test]
async fn refresh_follows_the_same_thread_after_reordering_without_publishing() {
    let (dir, store) = open().await;
    sample(&store).await;
    let gh = answer(HEAD, true);
    let keys = [Enter, Tab, Char('k'), Char('t'), Char('G')];
    let text = press(&dir, &store, &gh, &keys).await;
    assert!(
        text.contains("Updated reply") && text.contains("GitHub refreshed"),
        "{text}"
    );
    assert!(
        text.lines()
            .any(|s| s.contains('>') && s.contains("GitHub RIGHT  Resolved")),
        "{text}"
    );
    assert_eq!(count(&store, "SELECT count(*) FROM jobs").await, 1);
    assert_eq!(count(&store, "SELECT count(*) FROM publications").await, 0);
    assert_eq!(count(&store, "SELECT count(*) FROM runs").await, 1);
    assert_eq!(gh.seen(), []);
    assert_eq!(store.displayed_draft(1).await.findings[0].decision, "kept");
    let original = super::super::show(&store, &[Enter, Tab], 96).await;
    assert!(original.contains("Follow-up reply") && !original.contains("Updated reply"));
}

#[tokio::test]
async fn refresh_from_a_folded_tree_updates_counts_and_preserves_the_folder() {
    let (dir, store) = open().await;
    sample(&store).await;
    let text = press(
        &dir,
        &store,
        &answer(HEAD, true),
        &[Enter, Char('f'), Left, Left, Char('G')],
    )
    .await;
    assert!(
        text.contains("GitHub refreshed") && !text.contains("a.rs"),
        "{text}"
    );
    assert!(
        text.lines()
            .any(|s| s.contains("src/") && s.contains('>') && s.contains('0')),
        "{text}"
    );
    assert!(
        text.lines().any(|s| s.contains("n.txt") && s.contains('1')),
        "{text}"
    );
}

#[tokio::test]
async fn an_empty_refresh_can_clear_threads_without_resetting_the_ai_selection() {
    let (dir, store) = open().await;
    sample(&store).await;
    let gh = answer(HEAD, false);
    gh.discussion
        .lock()
        .unwrap()
        .as_mut()
        .unwrap()
        .threads
        .clear();
    let text = press(
        &dir,
        &store,
        &gh,
        &[Enter, Tab, Char('}'), Char('G'), Char('d')],
    )
    .await;
    assert!(
        text.contains("0 threads") && !text.contains("@alice"),
        "{text}"
    );
    assert_eq!(
        store.displayed_draft(1).await.findings[2].decision,
        "dropped"
    );
}

#[tokio::test]
async fn recovering_an_unavailable_snapshot_handles_truncation() {
    let (dir, store) = open().await;
    sample(&store).await;
    store
        .call(|c| c.execute("UPDATE drafts SET review_threads=NULL", []))
        .await
        .unwrap();
    let gh = answer(HEAD, false);
    gh.discussion.lock().unwrap().as_mut().unwrap().truncated = true;
    let text = press(&dir, &store, &gh, &[Enter, Char('G'), Tab]).await;
    assert!(
        text.contains("Updated reply") && text.contains("truncated"),
        "{text}"
    );
}
