use super::super::queue::key;
use super::{open, sample, show};
use crate::tui::run_scripted;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::KeyCode::{self, Char, Enter, Esc, Tab};

fn typed(prefix: &[KeyCode], text: &str) -> Vec<KeyCode> {
    let mut keys = prefix.to_vec();
    keys.push(Char('/'));
    keys.extend(text.chars().map(Char));
    keys.push(Enter);
    keys
}

#[tokio::test]
async fn diff_search_keeps_the_prompt_visible_for_ignored_keys() {
    let (_dir, store) = open().await;
    sample(&store).await;
    for ignored in [KeyCode::Left, Tab] {
        let mut keys = vec![Enter, Char('/'), Char('f'), Char('o'), Char('o'), ignored];
        let prompt = show(&store, &keys, 100).await;
        assert!(prompt.contains("/foo"), "{prompt}");
        keys.push(Esc);
        let closed = show(&store, &keys, 100).await;
        assert!(
            !closed.contains("/foo") && closed.contains("Check amount"),
            "{closed}"
        );
    }
}

#[tokio::test]
async fn diff_search_prompt_stays_on_empty_and_miss() {
    let (_dir, store) = open().await;
    sample(&store).await;
    let empty = show(&store, &[Enter, Char('/'), Enter], 100).await;
    assert!(!empty.contains("No matches"), "{empty}");
    assert!(empty.contains("Check amount"), "{empty}");
    let miss = show(&store, &typed(&[Enter], "zzz"), 100).await;
    assert!(
        miss.contains("No matches") && miss.contains("/zzz") && miss.contains("Check amount"),
        "{miss}"
    );
    let closed = show(&store, &[Enter, Char('/'), Char('z'), Enter, Esc], 100).await;
    assert!(
        !closed.contains("No matches") && closed.contains("Check amount"),
        "{closed}"
    );
}

#[tokio::test]
async fn diff_search_prompt_keeps_keys_until_the_draft_closes() {
    let (_dir, store) = open().await;
    sample(&store).await;
    let mut keys = typed(&[Enter, Tab], "price");
    keys.extend([Esc, Char('n')]);
    let next = show(&store, &keys, 100).await;
    assert!(next.contains("of 2"), "{next}");
    assert!(
        next.lines()
            .any(|line| line.contains('>') && line.contains("price();")),
        "{next}"
    );
    let mut left = typed(&[Enter], "price");
    left.extend([Esc, Esc, Enter, Tab, Char('n')]);
    let forgotten = show(&store, &left, 100).await;
    assert!(
        forgotten.contains("Tab returns to the draft for review actions."),
        "{forgotten}"
    );
    let help = run_scripted(&store, &[key(Char('?'))], TestBackend::new(80, 40))
        .await
        .unwrap()
        .to_string();
    assert!(help.contains("Search the saved patch"), "{help}");
    assert!(help.contains("Search by repo or PR number"), "{help}");
}

#[tokio::test]
async fn diff_search_prompt_without_a_patch_keeps_the_notice() {
    let (_dir, store) = open().await;
    super::super::queue::seed(&store, 1).await;
    let text = show(&store, &[Enter, Char('/')], 120).await;
    assert!(
        text.contains("Diff unavailable for this draft. Run review --force to capture it."),
        "{text}"
    );
}
