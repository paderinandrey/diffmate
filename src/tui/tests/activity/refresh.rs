use super::{Char, key, open, screen};
use crate::store::jobs::EnqueueRequest;
use crate::store::records::JobOrigin;
use crate::tui::{self, model::Session};
use ratatui::{Terminal, backend::TestBackend};

#[tokio::test]
async fn open_panel_follows_manual_jobs_without_a_second_key() {
    let (_tmp, store) = open().await;
    let mut session = Session::load(&store).await.unwrap();
    let mut screen = Terminal::new(TestBackend::new(110, 22)).unwrap();
    tui::draw_scripted(&mut screen, &mut session);
    tui::dispatch(
        &mut session,
        &store,
        &tui::idle(),
        key(Char('L')).into(),
        None,
    )
    .await
    .unwrap();
    tui::draw_scripted(&mut screen, &mut session);
    assert!(
        screen
            .backend()
            .to_string()
            .contains("No review events yet")
    );
    let pr = crate::pr_url::parse("https://github.com/o/r/pull/21").unwrap();
    let request = EnqueueRequest {
        origin: JobOrigin::Manual,
        force: false,
    };
    store
        .enqueue_review(&pr, &session.process_info(), request)
        .await
        .unwrap();
    tui::service(&mut session, &store, &tui::idle())
        .await
        .unwrap();
    tui::draw_scripted(&mut screen, &mut session);
    let shown = screen.backend().to_string();
    for piece in ["o/r#21", "Queued", "manual"] {
        assert!(shown.contains(piece), "{shown}");
    }
    assert_eq!(store.activity().await.unwrap().events.len(), 1);
}

#[tokio::test]
async fn poll_failure_and_last_success_are_visible_together_on_narrow_screens() {
    let (_tmp, store) = open().await;
    let process = crate::app::ProcessInfo {
        pid: 1,
        started_at_ms: 11,
    };
    store
        .apply_poll(vec![], vec![], 1_000, 60_000, &process)
        .await
        .unwrap();
    let failure = crate::error::Error::Command {
        program: "gh",
        args: "search prs".into(),
        detail: "timed out after 5s".into(),
    };
    store.record_poll_error(&failure, 2_000).await.unwrap();
    let view = screen(&store, &[Char('L')], 42, 14).await;
    for text in [
        "Watch offline",
        "Poll failed",
        "GitHub search timed out",
        "00:00:01Z",
        "00:00:02Z",
        "Direct requests  0",
    ] {
        assert!(view.contains(text), "{view}");
    }
    store
        .apply_poll(vec![], vec![], 3_000, 60_000, &process)
        .await
        .unwrap();
    let live = screen(&store, &[Char('L')], 120, 16).await;
    assert!(
        live.contains("Last successful poll") && !live.contains("Poll failed"),
        "{live}"
    );
}
