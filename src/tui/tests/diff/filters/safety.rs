use super::{open, sample, show};
use crate::tui::tests::{
    fake::Fake,
    publish,
    queue::{HEAD, count},
};
use ratatui::crossterm::event::KeyCode::{Char, Enter, Esc, Left, Right};

#[tokio::test]
async fn filters_capture_action_keys_and_cancel_on_small_screens() {
    let (_dir, store) = open().await;
    sample(&store).await;
    let mut keys = vec![
        Enter,
        Char('F'),
        Right,
        Char('a'),
        Char('d'),
        Char('k'),
        Char('G'),
        Char('K'),
    ];
    let screen = show(&store, &keys, 48).await;
    assert!(
        screen.contains("Review filters") && screen.contains("high"),
        "{screen}"
    );
    keys.push(Esc);
    assert!(show(&store, &keys, 76).await.contains("Check tax"));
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
async fn hidden_findings_still_gate_publication_and_appear_in_preview() {
    let (tmp, store) = open().await;
    sample(&store).await;
    let gh = Fake::new(HEAD);
    let keys = [Enter, Char('F'), Right, Enter, Char('k'), Char('a')];
    publish::press(&store, &publish::paths(&tmp), &gh, &keys).await;
    assert_eq!(gh.seen(), []);
    assert_eq!(count(&store, "SELECT count(*) FROM publications").await, 0);
    assert_eq!(
        count(
            &store,
            "SELECT count(*) FROM findings WHERE decision='undecided'"
        )
        .await,
        3
    );
    store.keep_undecided(1).await.unwrap();
    let preview = show(&store, &[Enter, Char('F'), Right, Enter, Char('p')], 110).await;
    for title in [
        "Check amount",
        "Removed check",
        "Check tax",
        "General issue",
    ] {
        assert!(preview.contains(title), "{preview}");
    }
}

#[tokio::test]
async fn empty_result_cannot_mutate_hidden_findings_and_reset_recovers_focus() {
    let (_tmp, store) = open().await;
    super::super::seed(&store, 1).await;
    let mut keys = vec![Enter, Char('F'), Left, Enter, Char('d')];
    let text = show(&store, &keys, 80).await;
    assert!(
        text.contains("No matching AI") && !text.contains("src/a.rs"),
        "{text}"
    );
    assert_eq!(
        store.displayed_draft(1).await.findings[0].decision,
        "undecided"
    );
    keys.extend([Char('0'), Char('k')]);
    let text = show(&store, &keys, 80).await;
    assert!(text.contains("src/a.rs") && text.contains("kept"), "{text}");
}

#[tokio::test]
async fn closing_a_draft_drops_its_filters() {
    let (_tmp, store) = open().await;
    sample(&store).await;
    let text = show(&store, &[Enter, Char('F'), Right, Enter, Esc, Enter], 84).await;
    assert!(
        text.contains("Check tax") && !text.contains("0 reset"),
        "{text}"
    );
}
