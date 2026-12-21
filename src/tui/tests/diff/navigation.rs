use super::{open, sample, show};
use ratatui::crossterm::event::KeyCode::{Char, Enter, Tab};

#[tokio::test]
async fn open_thread_shortcuts_cross_files_wrap_and_reveal_hidden_threads() {
    let (_dir, store) = open().await;
    sample(&store).await;
    store.call(|db| db.execute("UPDATE drafts SET review_threads=json_insert(review_threads,'$.items[#]',json(?1))",
        [r#"{"path":"n.txt","line":1,"side":"RIGHT","resolved":false,"outdated":false,"comments":[{"author":"eve","body":"Second question","created_at":"10:06"}]}"#])).await.unwrap();
    let mut keys = vec![Enter, Tab, Char('g'), Char('t')];
    for (who, next) in [
        ("@alice", 't'),
        ("@eve", 't'),
        ("@alice", 'T'),
        ("@eve", 'T'),
    ] {
        let text = show(&store, &keys, 88).await;
        assert!(
            text.lines().any(|s| s.contains(who) && s.contains('>')),
            "{text}"
        );
        keys.push(Char(next));
    }
    keys.push(Char('d'));
    let text = show(&store, &keys, 88).await;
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
async fn ai_keys_move_in_patch_order_and_keep_the_right_id() {
    let (_dir, store) = open().await;
    sample(&store).await;
    let text = show(
        &store,
        &[Enter, Char('}'), Char('k'), Char('}'), Char('d')],
        88,
    )
    .await;
    let draft = store.displayed_draft(1).await;
    assert_eq!(draft.findings[2].decision, "kept", "{text}");
    assert_eq!(draft.findings[1].decision, "dropped");
    assert_eq!(draft.findings[0].decision, "undecided");
    let text = show(&store, &[Enter, Char('{')], 88).await;
    assert!(
        text.lines()
            .any(|s| s.contains("Removed check") && s.contains('>')),
        "{text}"
    );
}

#[tokio::test]
async fn no_open_threads_keeps_the_current_selection() {
    let (_dir, store) = open().await;
    sample(&store).await;
    store.call(|db| db.execute("UPDATE drafts SET review_threads=json_set(review_threads,'$.items[0].resolved',json('true'))", [])).await.unwrap();
    let text = show(&store, &[Enter, Tab, Char('t')], 84).await;
    assert!(
        text.contains("No open GitHub threads") && text.contains("Check amount"),
        "{text}"
    );
}
