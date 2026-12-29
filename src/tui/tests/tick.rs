use super::queue::key;
use ratatui::crossterm::event::KeyCode;

#[tokio::test]
async fn a_tick_keeps_the_service_running() {
    let (tx, mut keys) = tokio::sync::mpsc::channel(2);
    let gate = std::sync::Arc::new(tokio::sync::Notify::new());
    let wait = std::sync::Arc::clone(&gate);
    let work = async move {
        wait.notified().await;
        Ok(())
    };
    tx.send(Ok(None)).await.unwrap();
    tx.send(Ok(Some(key(KeyCode::Char('j')).into())))
        .await
        .unwrap();
    let mut turn = std::pin::pin!(super::super::finish_or_quit(work, &mut keys));
    for _ in 0..20 {
        tokio::select! {
            biased;
            ended = &mut turn => panic!("service ended on a tick: {ended:?}"),
            () = tokio::task::yield_now() => {}
        }
    }
    gate.notify_one();
    let super::super::Turn::Finished(queued) = turn.await.unwrap() else {
        panic!("quit on a tick");
    };
    assert_eq!(queued.len(), 1);
    assert!(matches!(queued[0].key.code, KeyCode::Char('j')));
}

#[tokio::test]
async fn a_buffered_query_keeps_q_as_text_while_the_service_is_busy() {
    use super::queue::{open, seed};
    use crate::tui::{drive_queued, idle, model::Session};
    use ratatui::{Terminal, backend::TestBackend};

    let (_dir, store) = open().await;
    let mut session = Session::load(&store).await.unwrap();
    session.note_window(80, 12);
    let queued = buffered_query(&session).await;
    seed(&store, 1).await;
    session.reload_rows(&store).await.unwrap();
    session.note_window(80, 12);
    assert!(
        !drive_queued(&mut session, &store, &idle(), queued, None)
            .await
            .unwrap()
    );
    let mut terminal = Terminal::new(TestBackend::new(80, 12)).unwrap();
    crate::tui::draw_scripted(&mut terminal, &mut session);
    let text = terminal.backend().to_string();
    assert!(text.contains("/ query_"), "{text}");
}

async fn buffered_query(session: &crate::tui::model::Session) -> Vec<crate::tui::Captured> {
    use crate::tui::{Turn, keys::WaitingKeys, wait_for_work};

    let (tx, mut keys) = tokio::sync::mpsc::channel(8);
    for ch in "/query".chars() {
        tx.try_send(Ok(Some(key(KeyCode::Char(ch)).into())))
            .unwrap();
    }
    let work = async {
        let _drained = tx.reserve_many(tx.max_capacity()).await.unwrap();
        Ok(())
    };
    let input = WaitingKeys::for_session(session);
    let Turn::Finished(queued) = wait_for_work(work, &mut keys, input).await.unwrap() else {
        panic!("q in a pending search quit the TUI");
    };
    assert_eq!(queued.len(), 6);
    queued
}

#[tokio::test]
async fn a_buffered_draft_query_keeps_q_as_text_while_the_service_is_busy() {
    use crate::tui::{drive_queued, idle, model::Session};
    use ratatui::{Terminal, backend::TestBackend};

    let (_dir, store) = super::queue::open().await;
    super::diff::sample(&store).await;
    let mut session = Session::load(&store).await.unwrap();
    session.open_draft(&store).await.unwrap();
    let queued = buffered_query(&session).await;
    assert!(
        !drive_queued(&mut session, &store, &idle(), queued, None)
            .await
            .unwrap()
    );
    let mut terminal = Terminal::new(TestBackend::new(100, 20)).unwrap();
    crate::tui::draw_scripted(&mut terminal, &mut session);
    let text = terminal.backend().to_string();
    assert!(text.contains("/query"), "{text}");
}

#[tokio::test]
async fn ctrl_c_still_interrupts_work_after_a_buffered_slash() {
    use crate::tui::{Turn, keys::WaitingKeys, wait_for_work};
    use ratatui::crossterm::event::{KeyEvent, KeyModifiers};

    let (tx, mut keys) = tokio::sync::mpsc::channel(3);
    let interrupt = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
    for event in [key(KeyCode::Char('/')), key(KeyCode::Char('q')), interrupt] {
        tx.try_send(Ok(Some(event.into()))).unwrap();
    }
    drop(tx);
    let turn = wait_for_work(std::future::pending(), &mut keys, WaitingKeys::Searchable)
        .await
        .unwrap();
    assert!(matches!(turn, Turn::Quit));
    assert_eq!(keys.len(), 0);
}
