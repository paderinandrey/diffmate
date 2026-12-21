mod safety;

use super::{open, sample, show};
use ratatui::crossterm::event::KeyCode::{Char, Down, End, Enter, Esc, Home, Left, Right, Tab, Up};

#[tokio::test]
async fn severity_keeps_original_ids_and_skips_hidden_rows() {
    let (_dir, store) = open().await;
    sample(&store).await;
    let mut keys = vec![Enter, Char('F'), Left, Enter];
    let text = show(&store, &keys, 80).await;
    assert!(
        text.contains("Check tax") && text.contains("Overview") && !text.contains("Check amount"),
        "{text}"
    );
    keys.extend([End, Up, Char('k'), Home, Char(']'), Char('d'), Char('K')]);
    let text = show(&store, &keys, 80).await;
    let draft = store.displayed_draft(1).await;
    assert_eq!(draft.findings[2].decision, "kept", "{text}");
    assert_eq!(draft.findings[3].decision, "dropped");
    assert_eq!(draft.findings[0].decision, "undecided");
    assert_eq!(draft.findings[1].decision, "undecided");
    assert!(text.contains("hidden"), "{text}");
}

#[tokio::test]
async fn filtering_the_author_preserves_replies_and_can_be_reset() {
    let (_dir, store) = open().await;
    sample(&store).await;
    let mut keys = vec![Enter, Tab, Char('F'), Down, Down, Right, Enter];
    let text = show(&store, &keys, 90).await;
    assert!(
        text.contains("@alice") && text.contains("@bob") && !text.contains("@carol"),
        "{text}"
    );
    assert!(text.contains("Check tax"), "{text}");
    keys.extend([Char('F'), Down, Down, Right, Esc]);
    assert!(!show(&store, &keys, 90).await.contains("@carol"));
    keys.push(Char('0'));
    assert!(show(&store, &keys, 90).await.contains("@carol"));
}

#[tokio::test]
async fn resolved_filter_drives_jumps_tree_counts_and_detached_labels() {
    let (_dir, store) = open().await;
    sample(&store).await;
    let mut keys = vec![
        Enter,
        Char('f'),
        Char('F'),
        Right,
        Down,
        Right,
        Right,
        Enter,
    ];
    let tree = show(&store, &keys, 140).await;
    assert!(
        tree.contains("Changed files") && tree.contains("@carol") && !tree.contains("@alice"),
        "{tree}"
    );
    assert!(
        tree.contains("Check amount") && !tree.contains("Check tax"),
        "{tree}"
    );
    keys.extend([Esc, Char('t')]);
    let text = show(&store, &keys, 94).await;
    assert!(
        text.lines()
            .any(|l| l.contains('>') && l.contains("Resolved [outdated]")),
        "{text}"
    );
    assert!(
        !text.contains("@alice") && !text.contains("Check tax"),
        "{text}"
    );
}
