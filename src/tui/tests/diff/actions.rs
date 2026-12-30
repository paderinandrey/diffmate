use super::{open, sample, show};
use crate::tui::tests::{fake::Fake, publish, queue::HEAD};
use ratatui::crossterm::event::KeyCode::{Char, Down, Enter, Esc, Tab};

#[tokio::test]
async fn a_diff_without_findings_only_offers_navigation_and_review_actions() {
    let (_dir, store) = open().await;
    sample(&store).await;
    store
        .call(|db| db.execute_batch("DELETE FROM findings; UPDATE runs SET result = 'no_findings'"))
        .await
        .unwrap();
    for width in [100, 160] {
        let text = show(&store, &[Enter, Tab], width).await;
        assert_eq!(text.matches("No findings").count(), 1, "{text}");
        assert!(
            text.contains("V viewed") && text.contains("t/T threads"),
            "{text}"
        );
        for unavailable in ["k keep", "d drop", "e edit", "[ ] undecided", "{ } AI"] {
            assert!(!text.contains(unavailable), "{text}");
        }
    }
}

#[tokio::test]
async fn decisions_from_a_comment_use_its_own_id_and_side() {
    let (_dir, store) = open().await;
    sample(&store).await;
    let text = show(
        &store,
        &[Enter, Tab, Char('k'), Char(']'), Char('d'), Char(']')],
        88,
    )
    .await;
    let draft = store.displayed_draft(1).await;
    assert_eq!(draft.findings[0].decision, "kept");
    assert_eq!(draft.findings[1].decision, "dropped");
    assert_eq!(draft.findings[2].decision, "undecided");
    assert!(text.contains("Check tax"), "{text}");
    let text = show(&store, &[Enter, Tab, Char('[')], 80).await;
    assert!(text.contains("General issue"), "{text}");
}

#[tokio::test]
async fn a_folded_note_hides_its_body_and_esc_preserves_the_draft() {
    let (_dir, store) = open().await;
    sample(&store).await;
    let text = show(&store, &[Enter, Tab, Enter], 88).await;
    assert!(
        text.contains("Check amount") && !text.contains("Check quantity"),
        "{text}"
    );
    let text = show(&store, &[Enter, Tab, Enter, Enter], 88).await;
    assert!(text.contains("Check quantity"), "{text}");
    assert!(
        show(&store, &[Enter, Tab, Esc], 88)
            .await
            .contains("p preview")
    );
}

#[tokio::test]
async fn publication_shortcuts_and_github_comments_cannot_mutate_the_review() {
    let (dir, store) = open().await;
    sample(&store).await;
    store.keep_undecided(1).await.unwrap();
    let gh = Fake::new(HEAD);
    let keys = [
        Enter,
        Tab,
        Down,
        Down,
        Char('d'),
        Char('e'),
        Char('c'),
        Char('a'),
        Char('r'),
    ];
    publish::press(&store, &publish::paths(&dir), &gh, &keys).await;
    assert_eq!(gh.seen(), []);
    assert!(
        store
            .displayed_draft(1)
            .await
            .findings
            .iter()
            .all(|f| f.decision == "kept")
    );
    assert_eq!(
        crate::tui::tests::queue::count(&store, "SELECT count(*) FROM publications").await,
        0
    );
}
