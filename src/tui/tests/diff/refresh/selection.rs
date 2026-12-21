use super::{HEAD, answer, open, press, sample};
use ratatui::crossterm::event::KeyCode::{Char, Enter, Tab};

#[tokio::test]
async fn a_legacy_thread_without_an_id_follows_its_original_comment() {
    let (dir, store) = open().await;
    sample(&store).await;
    store
        .call(|db| {
            db.execute(
                "UPDATE drafts SET review_threads=json_remove(review_threads,'$.items[0].id')",
                [],
            )
        })
        .await
        .unwrap();
    let text = press(
        &dir,
        &store,
        &answer(HEAD, false),
        &[Enter, Tab, Char('t'), Char('G')],
    )
    .await;
    assert!(
        text.lines()
            .any(|s| s.contains('>') && s.contains("Updated reply")),
        "{text}"
    );
}

#[tokio::test]
async fn a_folded_thread_stays_folded_after_reordering() {
    let (dir, store) = open().await;
    sample(&store).await;
    let text = press(
        &dir,
        &store,
        &answer(HEAD, false),
        &[Enter, Tab, Char('t'), Enter, Char('G')],
    )
    .await;
    assert!(
        text.contains("GitHub RIGHT") && !text.contains("Updated reply"),
        "{text}"
    );
}

#[tokio::test]
async fn removing_the_selected_thread_does_not_redirect_decisions_to_ai() {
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
        &[Enter, Tab, Char('t'), Char('G'), Char('k')],
    )
    .await;
    assert!(text.contains("Select an AI finding"), "{text}");
    assert!(
        store
            .displayed_draft(1)
            .await
            .findings
            .iter()
            .all(|f| f.decision == "undecided")
    );
}

#[tokio::test]
async fn refresh_keeps_github_hidden_until_explicitly_shown() {
    let (dir, store) = open().await;
    sample(&store).await;
    let text = press(
        &dir,
        &store,
        &answer(HEAD, false),
        &[Enter, Tab, Char('g'), Char('G')],
    )
    .await;
    assert!(
        text.contains("GitHub threads hidden") && !text.contains("Updated reply"),
        "{text}"
    );
}
