use super::{
    draft::{frame, marked, seed_draft},
    queue::{self, key, open, seed},
};
use crate::tui::{Captured, draw_scripted, drive_queued, idle, model::Session};
use ratatui::{
    Terminal,
    backend::TestBackend,
    crossterm::event::KeyCode::{Backspace, Char, Down, End, Enter, Esc, Home},
};

#[tokio::test]
async fn search_and_jump_select_without_opening_or_dropping_targets() {
    let (_dir, store) = open().await;
    seed(&store, 1).await;
    seed(&store, 2).await;
    let mut session = Session::load(&store).await.unwrap();
    let mut terminal = Terminal::new(TestBackend::new(90, 12)).unwrap();
    for code in [
        Char('/'),
        Char('q'),
        Backspace,
        Char('R'),
        Char('#'),
        Char('1'),
        Enter,
    ] {
        draw_scripted(&mut terminal, &mut session);
        assert!(
            !super::super::dispatch(&mut session, &store, &idle(), key(code).into(), None)
                .await
                .unwrap()
        );
    }
    assert_eq!(session.selected_target(), Some(1));
    assert!(!session.on_draft());
    for code in [Home, Char('/'), Char('x'), Esc] {
        session.navigate(key(code)).unwrap();
    }
    assert_eq!(session.selected_target(), Some(2));
    assert_eq!(
        queue::count(
            &store,
            "SELECT count(*) FROM targets WHERE tracking='tracked'"
        )
        .await,
        2
    );
    for code in [Char('/'), Down, Enter, Char('k'), Char('j')] {
        session.navigate(key(code)).unwrap();
    }
    assert_eq!(session.selected_target(), Some(1));
}

#[tokio::test]
async fn undecided_navigation_wraps_skips_notes_and_keeps_k_as_keep() {
    let (_dir, store) = open().await;
    seed_draft(&store).await;
    let (_, rows) = frame(&store, &[Enter, Char('[')], 18).await;
    assert!(marked(&rows, "Loose"));
    let (_, rows) = frame(&store, &[Enter, End, Char(']')], 18).await;
    assert!(marked(&rows, "Pinned"));
    let (text, rows) = frame(&store, &[Enter, Char('k'), Char(']')], 18).await;
    assert!(marked(&rows, "Loose"));
    assert!(text.contains("1/2 decided"));
    let (text, _) = frame(&store, &[Enter, Char('K'), Char(']')], 18).await;
    assert!(text.contains("No undecided findings."));
    assert!(text.contains("2/2 decided"));
}

#[tokio::test]
async fn keys_captured_in_an_overlay_cannot_change_the_draft_after_closing() {
    let (_dir, store) = open().await;
    seed(&store, 1).await;
    let mut session = Session::load(&store).await.unwrap();
    session.open_draft(&store).await.unwrap();
    session.navigate(key(Char('p'))).unwrap();
    session.note_window(80, 8);
    let keys = [Esc, Char('k')].map(|code| Captured::from(key(code)));
    drive_queued(&mut session, &store, &idle(), keys.into(), None)
        .await
        .unwrap();
    assert_eq!(
        store.displayed_draft(1).await.findings[0].decision,
        "undecided"
    );
}
