mod guards;
mod reply;
mod safety;
mod ui;
use super::{key, open, sample};
use crate::{
    gh::{Access, Action, Discussion, Thread},
    store::{Store, thread_actions::Request},
    tui::{
        self,
        model::Session,
        tests::{
            fake::Fake,
            fixture,
            publish::paths,
            queue::{HEAD, count},
        },
    },
};
use ratatui::crossterm::event::KeyCode::{self, Char, Enter, Esc, Right, Tab};
use tempfile::TempDir;

async fn setup() -> (TempDir, Store, Fake) {
    let (tmp, store) = open().await;
    sample(&store).await;
    let gh = Fake::new(HEAD);
    *gh.discussion.lock().unwrap() = Some(discussion(&store).await);
    (tmp, store, gh)
}

async fn discussion(store: &Store) -> Discussion {
    let mut threads = store
        .patch(1)
        .await
        .unwrap()
        .unwrap()
        .threads
        .unwrap()
        .items;
    threads[0].access = Access {
        viewer_can_reply: true,
        viewer_can_resolve: true,
        viewer_can_unresolve: true,
    };
    Discussion {
        head: Some(HEAD.into()),
        comments: vec![],
        reviews: vec![],
        threads,
        truncated: false,
    }
}

fn request(gh: &Fake, action: Action) -> Request {
    let thread = gh.discussion.lock().unwrap().as_ref().unwrap().threads[0].clone();
    Request {
        thread,
        login: "me".into(),
        action,
    }
}

async fn run(store: &Store, gh: &Fake) -> String {
    assert!(crate::publish::serve_next(store, gh, 0).await.unwrap());
    store.thread_report(1, None).await.unwrap().unwrap().state
}

async fn press(
    tmp: &TempDir,
    store: &Store,
    gh: &Fake,
    session: &mut Session,
    codes: &[KeyCode],
) -> String {
    let git = crate::git::GitCli::new(&crate::procenv::InheritedEnv::from_pairs(Vec::new()));
    let settings = crate::config::Settings::default();
    let paths = paths(tmp);
    let mode = fixture::mode(gh, &git, &paths, &settings);
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(116, 28)).unwrap();
    for &k in codes {
        tui::apply(session, store, &mode, key(k), None)
            .await
            .unwrap();
        tui::service(session, store, &mode).await.unwrap();
        tui::draw_scripted(&mut terminal, session);
    }
    terminal.backend().to_string()
}

fn change(f: &Fake, edit: impl FnOnce(&mut Thread)) {
    edit(&mut f.discussion.lock().unwrap().as_mut().unwrap().threads[0]);
}
