use super::{Rig, cell, end_watch};
use crate::{
    gh::{Action, Discussion, Thread},
    store::thread_actions::Request,
    tui::Fake,
};

#[tokio::test(start_paused = true)]
async fn watch_delivers_a_confirmed_thread_action_without_a_review_job() {
    let rig = Rig::open().await;
    let review = rig.review;
    rig.store
        .call(move |db| {
            db.execute("UPDATE jobs SET state='succeeded' WHERE id=?1", [review])?;
            db.execute("UPDATE targets SET head_sha='abc123' WHERE id=1", [])?;
            db.execute("UPDATE drafts SET review_patch=X'01' WHERE id=1", [])
        })
        .await
        .unwrap();
    let thread:Thread=serde_json::from_value(serde_json::json!({
        "id":"T","resolved":false,"outdated":false,"comments":[{"author":"a","body":"hello","created_at":"10:03"}]
    })).unwrap();
    let gh = Fake::new("abc123");
    let mut live = thread.clone();
    live.access.viewer_can_resolve = true;
    *gh.discussion.lock().unwrap() = Some(Discussion {
        head: Some("abc123".into()),
        comments: vec![],
        reviews: vec![],
        threads: vec![live],
        truncated: false,
    });
    let request = Request {
        thread,
        login: "me".into(),
        action: Action::Resolve,
    };
    rig.store
        .queue_thread_action(1, request)
        .await
        .unwrap()
        .unwrap();
    let base = rig.deps(false);
    let deps = crate::runner::Deps {
        git: base.git,
        agent: base.agent,
        gh,
        settings: base.settings,
    };
    let mut signals = crate::review::signals::Signals::new().unwrap();
    let mut job = std::pin::pin!(super::super::run::jobs(
        &rig.config,
        &rig.store,
        &deps,
        &mut signals
    ));
    for _ in 0..10 {
        tokio::select! {
            biased;
            end=&mut job=>panic!("watch ended early: {end:?}"),
            ()=tokio::time::sleep(super::super::WATCH_LOCK_POLL)=>{}
        }
        if !rig.store.thread_work().await.unwrap() {
            break;
        }
    }
    assert_eq!(
        cell(&rig.store, "SELECT state FROM thread_actions").await,
        "succeeded"
    );
    end_watch();
    job.await.unwrap();
}
