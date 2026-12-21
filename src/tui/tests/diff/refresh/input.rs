use super::{count, key, open, paths, sample};
use crate::tui::{
    apply,
    reader::KeyGate,
    tests::{fixture, preflight::StallView},
};
use ratatui::crossterm::event::KeyCode::{self, Char, Esc};
use std::sync::Arc;

async fn stall(keys: &[KeyCode]) -> (bool, String) {
    let (dir, store) = open().await;
    sample(&store).await;
    let paths = paths(&dir);
    let mut session = fixture::open_session(&store, &paths.lock()).await;
    session.open_draft(&store).await.unwrap();
    let git = crate::git::GitCli::new(&crate::procenv::InheritedEnv::from_pairs(Vec::new()));
    let settings = crate::config::Settings::default();
    let mode = fixture::mode(&StallView, &git, &paths, &settings);
    let gate = Arc::new(KeyGate::new());
    let (tx, mut rx) = tokio::sync::mpsc::channel(8);
    for code in keys {
        tx.send(Ok(Some(key(*code).into()))).await.unwrap();
    }
    let start = tokio::time::Instant::now();
    let quit = apply(
        &mut session,
        &store,
        &mode,
        key(Char('G')),
        Some((&gate, &mut rx)),
    )
    .await
    .unwrap();
    if keys.is_empty() {
        assert_eq!(start.elapsed(), crate::gh::READ_TIMEOUT);
    }
    assert_eq!(count(&store, "SELECT count(*) FROM publications").await, 0);
    assert_eq!(count(&store, "SELECT count(*) FROM jobs").await, 1);
    assert_eq!(
        count(
            &store,
            "SELECT count(*) FROM findings WHERE decision != 'undecided'"
        )
        .await,
        0
    );
    (quit, session.notice().unwrap_or_default().into())
}

#[tokio::test(start_paused = true)]
async fn timeout_uses_the_read_budget() {
    let (quit, message) = stall(&[]).await;
    assert!(!quit && message.contains("timed out"));
}

#[tokio::test(start_paused = true)]
async fn escape_or_quit_interrupts_a_read_without_replaying_actions() {
    let (quit, message) = stall(&[Char('d'), Char('c'), Esc]).await;
    assert!(!quit && message.contains("cancelled"));
    assert!(stall(&[Char('q')]).await.0);
}
