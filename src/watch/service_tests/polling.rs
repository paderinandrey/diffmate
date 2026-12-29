mod own;

use super::{Rig, cell, end_watch};
use crate::gh::{DirectRequest, SearchResults};
use crate::git::Git;
use crate::pr_url::PrRef;
use crate::review::signals::Signals;
use crate::watch::poll::Schedule;
use std::time::Duration;

fn hit(number: u64) -> DirectRequest {
    DirectRequest {
        pr: PrRef {
            owner: "o".into(),
            repo: "r".into(),
            number,
        },
        is_draft: false,
    }
}

#[tokio::test(start_paused = true)]
async fn partial_search_keeps_discard_until_a_confirmed_absence_and_return() {
    let rig = Rig::open().await;
    let gh = rig.deps(false).gh;
    let store = &rig.store;
    let mut schedule = Schedule::new(&rig.config, store, &gh);
    gh.requests.lock().unwrap().hits = vec![hit(1), hit(2)];
    schedule.poll().await;
    let healthy = store.activity().await.unwrap().success.unwrap();
    assert_eq!(healthy.1, 2);
    store.discard(&hit(2).pr).await.unwrap();
    *gh.requests.lock().unwrap() = SearchResults {
        hits: vec![hit(3)],
        complete: false,
    };
    schedule.poll().await;
    let partial = store.activity().await.unwrap();
    assert_eq!(partial.success, Some(healthy));
    assert!(partial.error.is_some());
    let targets = store.poll_targets().await.unwrap();
    assert!(targets.iter().all(|row| row.request_seen));
    assert_eq!(targets[1].tracking, "untracked");
    assert_eq!(targets[2].queued_head, Some(super::remote::head()));

    *gh.requests.lock().unwrap() = SearchResults {
        hits: vec![hit(2)],
        complete: true,
    };
    schedule.poll().await;
    assert!(store.activity().await.unwrap().error.is_none());
    assert_eq!(store.poll_targets().await.unwrap()[1].tracking, "untracked");
    gh.requests.lock().unwrap().hits.clear();
    schedule.poll().await;
    assert_eq!(store.activity().await.unwrap().success.unwrap().1, 0);
    gh.requests.lock().unwrap().hits.push(hit(2));
    schedule.poll().await;
    assert_eq!(store.poll_targets().await.unwrap()[1].tracking, "tracked");
}

#[tokio::test(start_paused = true)]
async fn slow_github_reads_preserve_tracking_and_allow_the_next_target() {
    let rig = Rig::open().await;
    let mut gh = rig.deps(false).gh;
    let store = &rig.store;
    let first = store.poll_targets().await.unwrap().remove(0).pr;
    store.set_known_head(1, "previous").await.unwrap();
    gh.requests.lock().unwrap().hits.push(DirectRequest {
        pr: PrRef { number: 2, ..first },
        is_draft: false,
    });
    for search in [true, false] {
        gh.slow_search = search;
        gh.slow_view = Some(1);
        let start = tokio::time::Instant::now();
        let result =
            crate::watch::poll::once(&gh, store, &rig.config.settings, &rig.config.process).await;
        assert_eq!(start.elapsed(), Duration::from_secs(5));
        assert_eq!(result.is_err(), search);
        let targets = store.poll_targets().await.unwrap();
        assert_eq!(targets.len(), if search { 1 } else { 2 });
        assert_eq!(
            cell(store, "SELECT head_sha FROM targets WHERE id = 1").await,
            "previous"
        );
    }
}

#[tokio::test(start_paused = true)]
async fn polls_discover_requests_and_defer_ref_deletion_until_the_review_finishes() {
    let rig = Rig::open().await;
    let deps = rig.deps_pausing();
    let mut signals = Signals::new().unwrap();
    let mut watch = std::pin::pin!(crate::watch::run::jobs(
        &rig.config,
        &rig.store,
        &deps,
        &mut signals
    ));
    let mut agent = rig.seen.clone();
    tokio::select! {
        result = &mut watch => panic!("watch ended before review: {result:?}"),
        result = agent.wait_for(|inside| *inside) => result.unwrap(),
    };
    let active = PrRef {
        owner: "o".into(),
        repo: "r".into(),
        number: 1,
    };
    let other = PrRef {
        number: 2,
        ..active.clone()
    };
    deps.gh.requests.lock().unwrap().hits.push(DirectRequest {
        pr: other,
        is_draft: false,
    });
    *deps.gh.closed.lock().unwrap() = Some(active);
    tokio::time::advance(rig.config.settings.poll_interval()).await;
    let repo = rig.config.paths.repo_dir("o", "r");
    let head = "refs/diffmate/pull/1/head";
    let observed = async {
        for _ in 0..30 {
            if cell(&rig.store, "SELECT CAST(count(*) AS TEXT) FROM targets WHERE number = 2 AND tracking = 'tracked'").await == "1" {
                return;
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        panic!("new request not discovered during the first review");
    };
    tokio::select! {
        result = &mut watch => panic!("watch stopped while polling: {result:?}"),
        () = observed => {},
    }
    let review_state = format!("SELECT state FROM jobs WHERE id = {}", rig.review);
    assert_eq!(cell(&rig.store, &review_state).await, "running");
    assert_eq!(rig.store.pending_ref_cleanup().await.unwrap().len(), 1);
    assert!(deps.git.rev_parse(&repo, head).await.is_ok());
    rig.agent_go.send_replace(true);
    tokio::select! {
        result = &mut watch => panic!("watch ended after review: {result:?}"),
        () = async {
            for _ in 0..30 {
                if rig.store.pending_ref_cleanup().await.unwrap().is_empty() {
                    return;
                }
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
            panic!("closed ref not cleaned after review");
        } => {},
    }
    assert!(deps.git.rev_parse(&repo, head).await.is_err());
    end_watch();
    watch.await.unwrap();
}
