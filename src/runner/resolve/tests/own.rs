use super::{Deps, gh::FakeGh, git::FakeGit, resolve};
use crate::{
    app::ProcessInfo,
    config::Settings,
    paths::Paths,
    pr_url,
    store::{Store, poll::SeenRequest},
};

#[tokio::test]
async fn direct_request_takes_over_when_ownership_changes_after_start() {
    for enabled in [true, false] {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::from_home(dir.path());
        let store = Store::open(&paths).await.unwrap();
        let pr = pr_url::parse("https://github.com/o/r/pull/1").unwrap();
        let process = ProcessInfo {
            pid: 1,
            started_at_ms: 0,
        };
        let observed = |own_author| SeenRequest {
            pr: pr.clone(),
            own_author,
            is_draft: false,
            head_sha: Some("new-head".into()),
        };
        store
            .apply_poll(
                vec![observed(Some("previous-login".into()))],
                vec![],
                1,
                1,
                &process,
            )
            .await
            .unwrap();
        let job = store.next_runnable_job(2).await.unwrap().unwrap().job;
        let started = store.start_job(job.job_id).await.unwrap().unwrap();
        assert_eq!(started.own_author.as_deref(), Some("previous-login"));
        store
            .apply_poll(vec![observed(None)], vec![], 3, 1, &process)
            .await
            .unwrap();
        let mut settings = Settings::default();
        if enabled {
            settings.review.own_repositories.push("o/r".into());
        }
        let deps = Deps {
            git: FakeGit::default(),
            gh: FakeGh::default(),
            agent: (),
            settings,
        };
        let revision = resolve(&paths, &store, &deps, &pr, &job, &started)
            .await
            .unwrap();
        assert!(revision.is_some());
        assert_eq!(
            store.stored_result(job.job_id).await.unwrap().state,
            "running"
        );
        let target = store.poll_targets().await.unwrap().remove(0);
        assert!(target.request_seen && target.own_author.is_none());
    }
}
