use super::queue::{count, key, open, seed, text_of};
mod refresh;
use crate::{store::Store, tui::run_scripted};
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::KeyCode::{self, Char, Enter, Esc};

async fn screen(store: &Store, keys: &[KeyCode], width: u16, height: u16) -> String {
    let events = keys.iter().copied().map(key).collect::<Vec<_>>();
    let terminal = run_scripted(store, &events, TestBackend::new(width, height))
        .await
        .unwrap();
    text_of(&terminal)
}

#[tokio::test]
async fn empty_queue_can_open_the_log_and_return() {
    let (_tmp, store) = open().await;
    let queue = screen(&store, &[], 104, 20).await;
    assert!(queue.contains("L activity"), "{queue}");
    let log = screen(&store, &[Char('L')], 104, 20).await;
    assert!(
        log.contains("Activity Log") && log.contains("No review events yet"),
        "{log}"
    );
    assert!(log.contains("No successful GitHub poll yet"), "{log}");
    for close in [Esc, Char('L')] {
        assert_eq!(screen(&store, &[Char('L'), close], 104, 20).await, queue);
    }
    for (width, height) in [(1, 1), (24, 3), (44, 9)] {
        let _ = screen(&store, &[Char('L'), KeyCode::End], width, height).await;
    }
}

#[tokio::test]
async fn action_keys_inside_the_log_never_change_a_draft_or_start_work() {
    let (_tmp, store) = open().await;
    seed(&store, 1).await;
    let keys = [
        Enter,
        Char('L'),
        Char('k'),
        Char('d'),
        Char('a'),
        Char('c'),
        Char('r'),
        Char('n'),
        Char('x'),
        Char('y'),
        Enter,
    ];
    let log = screen(&store, &keys, 100, 16).await;
    assert!(log.contains("Activity Log"), "{log}");
    assert_eq!(count(&store, "SELECT count(*) FROM jobs").await, 1);
    assert_eq!(count(&store, "SELECT count(*) FROM publications").await, 0);
    assert_eq!(
        count(
            &store,
            "SELECT count(*) FROM findings WHERE decision='undecided'"
        )
        .await,
        1
    );
    let returned = screen(&store, &[Enter, Char('L'), Esc], 100, 16).await;
    assert!(
        returned.contains("Draft") && returned.contains("o/r#1"),
        "{returned}"
    );
}
