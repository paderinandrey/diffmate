use super::{key, open, sample};
use crate::gh::Discussion;
use crate::store::Store;
use crate::tui::tests::{
    fake::Fake,
    publish::paths,
    queue::{HEAD, count},
};
use ratatui::crossterm::event::KeyCode;
use serde_json::json;

fn answer(head: &str, resolved: bool) -> Fake {
    let gh = Fake::new(HEAD);
    let items = json!([
        {"id":"B","path":"n.txt","side":"RIGHT","line":1,"resolved":false,"outdated":false,
        "comments":[{"author":"bob","body":"Another file","created_at":"12:00"}]},
        {"id":"A","path":"src/a.rs","side":"RIGHT","line":4,"resolved":resolved,"outdated":false,
        "comments":[{"author":"alice","body":"Please check rounding","created_at":"10:03"},
        {"author":"eve","body":"Updated reply","created_at":"10:07"}]}
    ]);
    *gh.discussion.lock().unwrap() = Some(Discussion {
        head: Some(head.into()),
        comments: vec![],
        reviews: vec![],
        truncated: false,
        threads: serde_json::from_value(items).unwrap(),
    });
    gh
}

async fn press(tmp: &tempfile::TempDir, store: &Store, gh: &Fake, codes: &[KeyCode]) -> String {
    let git = crate::git::GitCli::new(&crate::procenv::InheritedEnv::from_pairs(Vec::new()));
    let events: Vec<_> = codes.iter().copied().map(key).collect();
    crate::tui::run_scripted_publish(
        store,
        &events,
        ratatui::backend::TestBackend::new(124, 31),
        &paths(tmp),
        gh,
        &git,
        &crate::config::Settings::default(),
    )
    .await
    .unwrap()
    .to_string()
}

mod failures;
mod input;
mod selection;
mod success;

mod filters {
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
}
