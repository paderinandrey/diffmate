use super::*;

#[tokio::test]
async fn stale_state_permissions_and_pending_reviews_all_prevent_writes() {
    for case in 0..8 {
        let (_tmp, store, gh) = setup().await;
        let mut action = request(&gh, Action::Resolve);
        match case {
            0 => change(&gh, |t| t.resolved = true),
            1 => change(&gh, |t| t.access.viewer_can_resolve = false),
            2 => change(&gh, |t| t.comments[0].body = "changed".into()),
            3 => change(&gh, |t| t.id = Some("other".into())),
            4 => gh.discussion.lock().unwrap().as_mut().unwrap().head = Some("b".repeat(40)),
            5 => gh.set_reviews(vec![crate::gh::ListedReview {
                id: "1".into(),
                state: "PENDING".into(),
                author: "me".into(),
                body: String::new(),
            }]),
            6 => action.login = "other".into(),
            _ => change(&gh, |t| t.incomplete = true),
        }
        assert!(
            store
                .queue_thread_action(1, action)
                .await
                .unwrap()
                .is_some()
        );
        assert_eq!(run(&store, &gh).await, "failed", "case {case}");
        assert_eq!(gh.changes.lock().unwrap().len(), 0);
    }
}

#[tokio::test]
async fn double_submit_and_crash_do_not_duplicate_a_reply() {
    let (_tmp, store, gh) = setup().await;
    let action = || request(&gh, Action::Reply("reviewed".into()));
    assert!(
        store
            .queue_thread_action(1, action())
            .await
            .unwrap()
            .is_some()
    );
    assert!(
        store
            .queue_thread_action(1, action())
            .await
            .unwrap()
            .is_none()
    );
    let job = store.claim_thread_action().await.unwrap().unwrap();
    assert!(store.begin_thread_send(job.id).await.unwrap());
    store.resolve_running(2, 0).await.unwrap();
    assert_eq!(
        store.thread_report(1, None).await.unwrap().unwrap().state,
        "unknown"
    );
    assert!(!crate::publish::serve_next(&store, &gh, 0).await.unwrap());
    assert_eq!(gh.changes.lock().unwrap().len(), 0);
}

#[tokio::test(start_paused = true)]
async fn ambiguous_response_or_timeout_does_not_retry() {
    for stall in [true, false] {
        let (_tmp, store, mut gh) = setup().await;
        gh.stall_update = stall;
        gh.post_error = Some("connection dropped");
        assert!(
            store
                .queue_thread_action(1, request(&gh, Action::Reply("one".into())))
                .await
                .unwrap()
                .is_some()
        );
        assert_eq!(run(&store, &gh).await, "unknown");
        assert!(!crate::publish::serve_next(&store, &gh, 3).await.unwrap());
        assert_eq!(gh.changes.lock().unwrap().len(), 1);
    }
}
#[tokio::test]
async fn switch_after_identity_check_cannot_change_the_writing_account() {
    use std::os::unix::fs::PermissionsExt;
    let (tmp, store, fixture) = setup().await;
    let job = request(&fixture, Action::Resolve);
    store.queue_thread_action(1, job).await.unwrap().unwrap();
    let dir = tmp.path();
    let script = dir.join("gh");
    let page = serde_json::json!({"pageInfo":{"hasNextPage":false},"nodes":[]});
    let mut comments = page.clone();
    let roots = discussion(&store).await;
    let t = &roots.threads[0];
    comments["nodes"] = serde_json::Value::Array(
        t.comments
            .iter()
            .map(|c| {
                serde_json::json!({
                    "author":{"login":c.author},"body":c.body,"createdAt":c.created_at
                })
            })
            .collect(),
    );
    let live = serde_json::json!({"data":{"repository":{"pullRequest":{
    "headRefOid":HEAD,"comments":page,"reviews":page,"reviewThreads":{
        "pageInfo":{"hasNextPage":false},"nodes":[{
            "id":"A","isResolved":false,"isOutdated":false,"diffSide":"RIGHT",
            "viewerCanResolve":true,"path":t.path,"line":t.line,"comments":comments
        }]}}}}});
    tokio::fs::write(dir.join("discussion"), live.to_string())
        .await
        .unwrap();
    let fake = r#"#!/bin/sh
case "$1 $2" in
  'auth token')
    case "$*" in
      'auth token --help') echo '  -h, --hostname string'; echo '  -u, --user string' ;;
      'auth token --hostname github.com') printf '%s\n' fixture-account ;;
      *) exit 1 ;;
    esac ;;
  'api user') : > "$HOME/switched"; printf '%s\n' '{"login":"me"}' ;;
  'api --paginate') printf '%s\n' '[]' ;;
  'api graphql')
    if test "$3" = --input; then
      test -e "$HOME/switched" || exit 1
      /bin/cat >/dev/null
      if test "$GH_TOKEN" = fixture-account; then echo me; else echo other; fi > "$HOME/actor"
      printf '%s\n' '{"data":{"change":{"thread":{"id":"A","isResolved":true}}}}'
    else /bin/cat "$HOME/discussion"; fi ;;
  *) exit 1 ;;
esac
"#;
    tokio::fs::write(&script, fake).await.unwrap();
    tokio::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o700))
        .await
        .unwrap();
    let env = crate::procenv::InheritedEnv::from_pairs(vec![
        ("HOME".into(), dir.into()),
        ("PATH".into(), dir.into()),
    ]);
    let gh = crate::gh::GhCli::new(&env);
    assert!(crate::publish::serve_next(&store, &gh, 0).await.unwrap());
    assert_eq!(
        tokio::fs::read_to_string(dir.join("actor")).await.unwrap(),
        "me\n"
    );
}

#[tokio::test]
async fn a_denied_check_keeps_a_safe_reason_and_never_issues_the_write() {
    let (_tmp, store, gh) = setup().await;
    store
        .queue_thread_action(1, request(&gh, Action::Resolve))
        .await
        .unwrap()
        .unwrap();
    *gh.discussion.lock().unwrap() = None;
    assert_eq!(run(&store, &gh).await, "failed");
    let reason = store.thread_report(1, None).await.unwrap().unwrap().message;
    assert!(
        reason.contains("GitHub CLI failed") && reason.contains("Nothing sent"),
        "{reason}"
    );
    assert_eq!(gh.changes.lock().unwrap().len(), 0);
}
