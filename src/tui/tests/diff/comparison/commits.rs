use super::{key, next, open, sample};
use crate::{
    config::Settings,
    git::{GitCli, viewer_sample},
    procenv::InheritedEnv,
    tui::{
        run_scripted_publish,
        tests::{fake::Fake, publish::paths},
    },
};
use ratatui::{
    backend::TestBackend,
    crossterm::event::KeyCode::{Char, Enter, Tab},
};

#[tokio::test]
async fn comparison_diffs_only_reviewed_commits_not_a_later_push_or_failed_run() {
    let (tmp, store) = open().await;
    sample(&store).await;
    let paths = paths(&tmp);
    let repo = paths.repo_dir("o", "r");
    let (old, new) = viewer_sample(&repo).await;
    let gh = Fake::new(&new);
    let cli = GitCli::new(&InheritedEnv::capture());
    let settings = Settings::default();
    next(&store, old.clone(), new.clone()).await;
    store.set_known_head(1, "unreviewed").await.unwrap();
    store.call(|db| {
        db.execute_batch("INSERT INTO runs(id,target_id,job_id,state,failure_kind,head_sha,merge_base_sha,base_tip_sha,base_ref,created_at)
        VALUES(3,1,2,'failed','timeout','bad','base','base','main',2)")
    }).await.unwrap();
    let show = async || {
        run_scripted_publish(
            &store,
            &[Enter, Char('C'), Tab].map(key),
            TestBackend::new(110, 26),
            &paths,
            &gh,
            &cli,
            &settings,
        )
        .await
        .unwrap()
        .to_string()
    };
    let text = show().await;
    for part in [&old[..12], &new[..12], "-old value", "+new value"] {
        assert!(text.contains(part), "{part} not in {text}");
    }
    assert!(!text.contains("+moved"));
    tokio::fs::rename(&repo, tmp.path().join("unavailable"))
        .await
        .unwrap();
    let missing = show().await;
    assert!(
        missing.contains("Local comparison unavailable"),
        "{missing}"
    );
    assert_eq!(gh.seen(), [] as [crate::gh::ReviewRequest; 0]);
}
