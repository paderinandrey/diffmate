use super::{HEAD, answer, count, open, press, sample};
use ratatui::crossterm::event::KeyCode::{Char, Enter, Tab};

#[tokio::test]
async fn failed_refresh_keeps_the_last_good_snapshot() {
    let (dir, store) = open().await;
    sample(&store).await;
    let text = press(
        &dir,
        &store,
        &answer(HEAD, false),
        &[Enter, Tab, Char('G'), Char('G')],
    )
    .await;
    assert!(
        text.contains("Refresh failed") && text.contains("Updated reply"),
        "{text}"
    );
}

#[tokio::test]
async fn a_different_head_marks_the_draft_stale_and_detaches_new_threads() {
    let (dir, store) = open().await;
    sample(&store).await;
    let text = press(
        &dir,
        &store,
        &answer(&"b".repeat(40), false),
        &[Enter, Tab, Char('G')],
    )
    .await;
    assert!(
        text.contains("stale:") && text.contains("unplaced") && text.contains("Updated reply"),
        "{text}"
    );
    assert_eq!(store.displayed_draft(1).await.head, HEAD);
}

#[tokio::test]
async fn newer_head_observations_win_over_a_slow_refresh() {
    let (dir, store) = open().await;
    sample(&store).await;
    store
        .call(|c| {
            c.execute(
                "UPDATE targets SET head_sha=?1, head_checked_at=?2",
                rusqlite::params!["b".repeat(40), crate::store::now_ms() + 60_000],
            )
        })
        .await
        .unwrap();
    let text = press(&dir, &store, &answer(HEAD, false), &[Enter, Tab, Char('G')]).await;
    assert!(
        text.contains("changed during refresh")
            && text.contains("Follow-up reply")
            && !text.contains("Updated reply"),
        "{text}"
    );
    assert_eq!(
        count(
            &store,
            "SELECT count(*) FROM targets WHERE head_sha LIKE 'bbb%'"
        )
        .await,
        1
    );
}

#[tokio::test]
async fn invalid_head_retains_the_previous_snapshot_and_freshness() {
    let (dir, store) = open().await;
    sample(&store).await;
    let text = press(
        &dir,
        &store,
        &answer("unknown", false),
        &[Enter, Tab, Char('G')],
    )
    .await;
    assert!(
        text.contains("Refresh failed")
            && text.contains("Follow-up reply")
            && !text.contains("Updated reply"),
        "{text}"
    );
    let draft = store.displayed_draft(1).await;
    assert!(draft.freshness.starts_with("current:"));
}

#[tokio::test]
async fn drafts_without_a_saved_patch_do_not_contact_github() {
    let (dir, store) = open().await;
    super::super::seed(&store, 1).await;
    let gh = answer(HEAD, false);
    let text = press(&dir, &store, &gh, &[Enter, Char('G')]).await;
    assert!(text.contains("Refresh unavailable"), "{text}");
    assert!(gh.discussion.lock().unwrap().is_some());
}
