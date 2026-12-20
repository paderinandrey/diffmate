use super::{
    draft::{frame, seed_draft},
    fake::Fake,
    publish,
    queue::{self, HEAD, open},
};
use crate::tui::{model::Session, run_scripted};
use ratatui::{
    backend::TestBackend,
    crossterm::event::KeyCode::{Char, End, Enter, Esc},
};

#[tokio::test]
async fn preview_separates_locations_and_omits_private_content_and_markers() {
    let (_dir, store) = open().await;
    seed_draft(&store).await;
    let (partial, _) = frame(&store, &[Enter, Char('p')], 24).await;
    assert!(partial.contains("2 undecided"), "{partial}");
    assert!(!partial.contains("anchored body") && !partial.contains("missing CI"));
    store.set_decision("pinned", "kept").await.unwrap();
    store.set_decision("loose", "dropped").await.unwrap();
    let (preview, _) = frame(&store, &[Enter, Char('p')], 24).await;
    for part in [
        "read only",
        "1 inline",
        "1 dropped",
        "Future improvements",
        "note one",
        "src/a.rs:4  RIGHT",
        "anchored body",
    ] {
        assert!(preview.contains(part), "{part} missing from {preview}");
    }
    for part in ["loose body", "missing CI", "<!-- diffmate:"] {
        assert!(!preview.contains(part), "{preview}");
    }
    store.set_decision("loose", "kept").await.unwrap();
    let (included, _) = frame(&store, &[Enter, Char('i'), Char('p')], 28).await;
    assert!(included.contains("1 general") && included.contains("loose body"));
    assert!(included.contains("Limitation: missing CI"));
}

#[tokio::test]
async fn preview_and_help_cannot_publish_or_change_a_decision() {
    let (tmp, store) = open().await;
    publish::seed(&store).await;
    let gh = Fake::new(HEAD);
    let paths = publish::paths(&tmp);
    for key in ['p', '?'] {
        let keys = [
            Enter,
            Char(key),
            Char('a'),
            Char('r'),
            Char('c'),
            Char('d'),
            Enter,
            Esc,
        ];
        publish::press(&store, &paths, &gh, &keys).await;
        assert_eq!(gh.seen(), []);
        assert_eq!(
            queue::count(&store, "SELECT count(*) FROM publications").await,
            0
        );
        assert_eq!(store.displayed_draft(1).await.findings[0].decision, "kept");
    }
    publish::press(&store, &paths, &gh, &[Enter, Char('p'), Esc, Char('c')]).await;
    let sent = gh.seen();
    assert_eq!(sent.len(), 1);
    assert_eq!(
        sent[0].comments[0].body,
        "Title\n\nBody\n\n<!-- diffmate:finding=f1 -->"
    );
}

#[tokio::test]
async fn a_long_preview_scrolls_and_closes_when_another_session_edits() {
    let (_dir, store) = open().await;
    publish::seed(&store).await;
    let keys = [Enter, Char('p'), End].map(queue::key);
    let preview = run_scripted(&store, &keys, TestBackend::new(34, 6))
        .await
        .unwrap();
    assert!(preview.to_string().contains("Body"), "{preview}");
    let mut session = Session::load(&store).await.unwrap();
    session.open_draft(&store).await.unwrap();
    session.navigate(queue::key(Char('p'))).unwrap();
    store.set_decision("f1", "dropped").await.unwrap();
    session.reload(&store).await.unwrap();
    assert!(session.panel.is_none());
    assert!(session.notice().unwrap().contains("changed"));
}
