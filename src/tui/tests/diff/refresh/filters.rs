use super::{HEAD, answer, open, press, sample};
use ratatui::crossterm::event::KeyCode::{Char, Down, Enter, Left, Right, Tab};

#[tokio::test]
async fn refreshing_rechecks_resolved_status_and_keeps_the_selected_author() {
    let (dir, store) = open().await;
    sample(&store).await;
    let keys = [
        Enter,
        Tab,
        Char('F'),
        Down,
        Right,
        Down,
        Right,
        Enter,
        Char('G'),
        Char('t'),
    ];
    let text = press(&dir, &store, &answer(HEAD, true), &keys).await;
    assert!(
        text.contains("GH open @alice 0/2") && text.contains("No matching GitHub threads"),
        "{text}"
    );
    assert!(
        !text.contains("Updated reply") && !text.contains("Another file"),
        "{text}"
    );
}

#[tokio::test]
async fn a_missing_author_is_not_replaced_by_a_new_login_after_refresh() {
    let (dir, store) = open().await;
    sample(&store).await;
    let mut keys = vec![Enter, Tab, Char('F'), Down, Down, Left, Enter, Char('G')];
    let text = press(&dir, &store, &answer(HEAD, false), &keys).await;
    assert!(
        text.contains("GH all @carol 0/2") && !text.contains("Updated reply"),
        "{text}"
    );
    keys.push(Char('0'));
    let text = press(&dir, &store, &answer(HEAD, false), &keys).await;
    assert!(text.contains("Updated reply"), "{text}");
}
