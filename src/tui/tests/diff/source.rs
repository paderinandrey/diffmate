use super::{key, open, sample};
use crate::tui::{model::Session, tests::publish::paths};
use ratatui::crossterm::event::KeyCode::{Char, Tab};

#[tokio::test]
async fn source_locations_follow_the_reviewed_sha_and_renamed_path() {
    let (dir, store) = open().await;
    sample(&store).await;
    store.set_known_head(1, "moved").await.unwrap();
    let paths = paths(&dir);
    let mut session = Session::load(&store).await.unwrap();
    session.open_draft(&store).await.unwrap();
    session.navigate(key(Tab)).unwrap();
    let draft = store.displayed_draft(1).await;
    let current = session
        .viewer
        .as_ref()
        .unwrap()
        .location(&draft, &paths)
        .unwrap();
    assert_eq!(current.sha, crate::tui::tests::queue::HEAD);
    assert_eq!(current.path, "src/a.rs");
    assert_eq!(current.line, 4);
    session.navigate(key(Char(']'))).unwrap();
    let viewer = session.viewer.as_mut().unwrap();
    viewer.align(&draft, 1);
    let left = viewer.location(&draft, &paths).unwrap();
    assert_eq!(left.sha, "a".repeat(40));
    assert_eq!(left.path, "src/old.rs");
    assert_eq!(left.line, 4);
}
#[tokio::test]
async fn inline_edit_updates_the_existing_decision_and_preserves_the_anchor() {
    use crate::tui::run_scripted_with;
    use ratatui::crossterm::event::KeyCode::Enter;
    use std::os::unix::fs::PermissionsExt;
    let (tmp, store) = open().await;
    sample(&store).await;
    let editor = tmp.path().join("editor");
    tokio::fs::write(
        &editor,
        "#!/bin/sh\nprintf 'Updated title\\n\\nNew explanation' > \"$1\"\n",
    )
    .await
    .unwrap();
    tokio::fs::set_permissions(&editor, std::fs::Permissions::from_mode(0o700))
        .await
        .unwrap();
    let keys = [Enter, Tab, Char('e')].map(key);
    let result = run_scripted_with(
        &store,
        &keys,
        ratatui::backend::TestBackend::new(90, 24),
        editor.to_str(),
        Some(tmp.path()),
    )
    .await
    .unwrap();
    let text = result.to_string();
    assert!(
        text.contains("Updated title") && text.contains("New explanation"),
        "{text}"
    );
    let draft = store.displayed_draft(1).await;
    assert_eq!(draft.findings[0].decision, "edited");
    assert_eq!(draft.findings[0].line, Some(4));
    assert_eq!(draft.findings[1].decision, "undecided");
}
