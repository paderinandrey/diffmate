use super::{Rig, Schedule, hit};
use crate::gh::SearchResults;

#[tokio::test(start_paused = true)]
async fn partial_own_search_does_not_block_direct_requests_or_confirmed_removals() {
    let mut rig = Rig::open().await;
    rig.config
        .settings
        .review
        .own_repositories
        .push("o/r".into());
    let mut gh = rig.deps(false).gh;
    let store = &rig.store;
    store.discard(&hit(1).pr).await.unwrap();
    gh.authored = SearchResults {
        hits: vec![hit(2), hit(3)],
        complete: false,
    };
    gh.requests.lock().unwrap().hits = vec![hit(2)];
    Schedule::new(&rig.config, store, &gh).poll().await;
    let snapshot = store.activity().await.unwrap();
    assert!(snapshot.success.is_none() && snapshot.error.is_some());
    let targets = store.poll_targets().await.unwrap();
    assert_eq!(targets[0].pr.number, 2);
    assert!(targets[0].request_seen && targets[0].own_author.is_none());
    assert_eq!(targets[1].own_author.as_deref(), Some("me"));
    gh.requests.lock().unwrap().hits.push(hit(1));
    Schedule::new(&rig.config, store, &gh).poll().await;
    let targets = store.poll_targets().await.unwrap();
    assert_eq!(targets[0].pr.number, 1);
    assert_eq!(targets[0].tracking, "tracked");
}

#[tokio::test(start_paused = true)]
async fn partial_direct_search_does_not_unlock_discarded_own_prs() {
    let mut rig = Rig::open().await;
    rig.config
        .settings
        .review
        .own_repositories
        .push("o/r".into());
    let mut gh = rig.deps(false).gh;
    let store = &rig.store;
    gh.authored.hits = vec![hit(2), hit(3)];
    let mut schedule = Schedule::new(&rig.config, store, &gh);
    schedule.poll().await;
    for number in [2, 3] {
        store.discard(&hit(number).pr).await.unwrap();
    }
    *gh.closed.lock().unwrap() = Some(hit(3).pr);
    gh.requests.lock().unwrap().complete = false;
    schedule.poll().await;
    assert_eq!(store.pending_ref_cleanup().await.unwrap().len(), 1);
    *gh.closed.lock().unwrap() = None;
    gh.requests.lock().unwrap().clone_from(&gh.authored);
    schedule.poll().await;
    let targets = store.poll_targets().await.unwrap();
    assert_eq!(targets.len(), 3);
    for target in &targets[1..] {
        assert_eq!(target.tracking, "untracked");
        assert!(target.request_seen);
    }
}
