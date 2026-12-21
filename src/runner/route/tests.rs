use super::{Author, Mode, decide};

#[test]
fn priority_and_permissions() {
    use Mode::{Auto, Codex, Grok};
    let allowed = Some("chosen-model");
    for (mode, default, model, author, want) in [
        (Auto, Grok, allowed, Some(Author::Claude), Some("codex")),
        (Auto, Codex, allowed, Some(Author::Codex), Some("grok")),
        (Auto, Codex, allowed, None, Some("codex")),
        (Auto, Grok, allowed, None, Some("grok")),
        (Grok, Codex, allowed, Some(Author::Claude), Some("grok")),
        (Codex, Grok, allowed, Some(Author::Codex), Some("codex")),
        (Auto, Codex, None, Some(Author::Claude), Some("grok")),
        (Codex, Grok, None, None, None),
    ] {
        let chosen = decide(mode, default, true, model, author);
        assert_eq!(chosen.as_ref().ok().map(super::Choice::provider), want);
    }
}

#[tokio::test]
async fn retry_keeps_the_reviewer_but_honors_permission_revocation() {
    use crate::{
        app::ProcessInfo,
        paths::Paths,
        runner::FakeGit,
        store::{
            Store,
            jobs::EnqueueRequest,
            records::{JobOrigin, Revision},
        },
    };
    let temp = tempfile::tempdir().unwrap();
    let store = Store::open(&Paths::from_home(temp.path())).await.unwrap();
    let pr = crate::pr_url::parse("https://github.com/o/r/pull/1").unwrap();
    let process = ProcessInfo {
        pid: 1,
        started_at_ms: 0,
    };
    let request = || EnqueueRequest {
        origin: JobOrigin::Manual,
        force: false,
    };
    let job = store
        .enqueue_as(&pr, &process, request(), Some(Mode::Codex))
        .await
        .unwrap()
        .job;
    let same = store
        .enqueue_as(&pr, &process, request(), Some(Mode::Codex))
        .await
        .unwrap();
    assert!(same.attached);
    let other = store
        .enqueue_as(&pr, &process, request(), Some(Mode::Grok))
        .await
        .unwrap();
    assert!(!other.attached);
    let revision = Revision {
        head_sha: "h".repeat(40),
        merge_base_sha: "b".repeat(40),
        base_tip_sha: "b".repeat(40),
        base_ref: "main".into(),
    };
    let selected = super::Choice {
        codex_model: Some("chosen".into()),
        reason: "manual",
    };
    store
        .insert_review(&job, &revision, &selected)
        .await
        .unwrap();
    let mut policy = super::Policy {
        codex_model: Some("chosen".into()),
        codex_repositories: vec!["o/r".into()],
        ..super::Policy::default()
    };
    let git = FakeGit::default();
    let ids = (&store, job.job_id);
    let result = super::select(&policy, &pr, temp.path(), &git, &revision, ids, None)
        .await
        .unwrap();
    assert_eq!(result.provider(), "codex");
    assert_eq!(result.reason, "retry");
    policy.codex_repositories.clear();
    assert!(
        super::select(&policy, &pr, temp.path(), &git, &revision, ids, None)
            .await
            .is_err()
    );
}
