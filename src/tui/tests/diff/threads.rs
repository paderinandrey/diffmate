use super::{open, sample, show};
use ratatui::crossterm::event::KeyCode::{Char, End, Enter, Tab};

#[tokio::test]
async fn comments_follow_their_side_and_g_toggles_only_github() {
    let (_dir, store) = open().await;
    sample(&store).await;
    let text = show(&store, &[Enter, Tab], 96).await;
    let find = |needle: &str| {
        text.find(needle)
            .unwrap_or_else(|| panic!("missing {needle} in {text}"))
    };
    assert!(find("old_price") < find("AI LEFT"));
    assert!(find("AI LEFT") < find("new_price"));
    assert!(find("new_price") < find("Check amount"));
    assert!(find("Check amount") < find("Check tax"));
    assert!(find("Check tax") < find("GitHub RIGHT"));
    assert!(find("@alice") < find("@bob"));
    for word in [
        "Unresolved",
        "Follow-up reply",
        "Resolved [outdated]",
        "Earlier revision",
    ] {
        assert!(text.contains(word), "{word} in {text}");
    }
    let hidden = show(&store, &[Enter, Tab, Char('g')], 96).await;
    assert!(!hidden.contains("@alice") && hidden.contains("Check amount"));
}

#[tokio::test]
async fn unknown_revisions_never_look_like_current_comments() {
    let (_dir, store) = open().await;
    sample(&store).await;
    store.call(|db|db.execute("UPDATE drafts SET review_threads=json_set(review_threads,'$.matched',json('false'),'$.truncated',json('true'))",[])).await.unwrap();
    let text = show(&store, &[Enter, Tab, End], 92).await;
    assert!(
        text.contains("unplaced") && text.contains("truncated"),
        "{text}"
    );
    assert!(
        text.contains("head mismatch") && text.contains("outdated"),
        "{text}"
    );
}
#[tokio::test]
async fn unanchored_notes_do_not_highlight_an_unrelated_line() {
    let (_dir, store) = open().await;
    sample(&store).await;
    let wide = show(&store, &[Enter, End], 150).await;
    assert!(
        wide.contains("No diff anchor selected") && !wide.contains("new_price"),
        "{wide}"
    );
    let code = show(&store, &[Enter, End, Tab], 150).await;
    assert!(code.contains("new_price"), "{code}");
}
