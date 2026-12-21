use super::{open, sample, show};
use ratatui::crossterm::event::KeyCode::{Char, Down, End, Enter, Esc, Home, Left, Right, Tab, Up};

#[tokio::test]
async fn tree_counts_by_folder_and_opens_the_selected_file() {
    let (_dir, store) = open().await;
    sample(&store).await;
    let files = show(&store, &[Enter, Char('f')], 124).await;
    for name in [
        "Changed files",
        "src/",
        "a.rs",
        "n.txt",
        "AI",
        "Open GH",
        "src/old.rs -> src/a.rs",
        "Check amount",
        "@alice",
    ] {
        assert!(files.contains(name), "{name} missing in {files}");
    }
    for name in ["src/", "a.rs"] {
        let row = files
            .lines()
            .find(|s| s.contains(name) && s.contains('3') && s.contains('1'));
        assert!(row.is_some(), "{files}");
    }
    let next = show(&store, &[Enter, Char('f'), Home, Enter], 72).await;
    assert!(
        next.contains("second file") && !next.contains("Check amount"),
        "{next}"
    );
    let prev = show(&store, &[Enter, Tab, Char('f'), End, Up, Up, Enter], 72).await;
    assert!(prev.contains("second file"), "{prev}");
}

#[tokio::test]
async fn tree_folds_and_restores_the_previous_view_on_cancel() {
    let (_dir, store) = open().await;
    sample(&store).await;
    let before = [Enter, Tab, Char('v'), Down];
    let mut keys = before.to_vec();
    keys.extend([Char('f'), Left, Left]);
    let folded = show(&store, &keys, 62).await;
    assert!(
        folded.contains("src/") && !folded.contains("a.rs"),
        "{folded}"
    );
    keys.extend([Right, Down]);
    let expanded = show(&store, &keys, 62).await;
    assert!(expanded.contains("a.rs"), "{expanded}");
    keys.extend([Home, Esc]);
    assert_eq!(
        show(&store, &keys, 116).await,
        show(&store, &before, 116).await
    );
}

#[tokio::test]
async fn tree_captures_actions_without_changing_the_draft() {
    let (_dir, store) = open().await;
    sample(&store).await;
    let mut keys = vec![Enter, Tab, Char('f')];
    keys.extend("kdeKxarcnO ".chars().map(Char));
    let text = show(&store, &keys, 84).await;
    assert!(text.contains("Changed files"), "{text}");
    assert!(
        store
            .displayed_draft(1)
            .await
            .findings
            .iter()
            .all(|f| f.decision == "undecided")
    );
    assert_eq!(
        crate::tui::tests::queue::count(&store, "SELECT count(*) FROM publications").await,
        0
    );
}
