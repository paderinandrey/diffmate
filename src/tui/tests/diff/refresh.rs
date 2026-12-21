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
mod filters;
mod input;
mod selection;
mod success;
