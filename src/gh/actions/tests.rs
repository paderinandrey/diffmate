use super::*;
#[test]
fn reply_body_and_thread_id_are_separate_from_query_text() {
    let action = Action::Reply("text\n\" } @strange".to_string());
    let payload = action.payload("T");
    assert_eq!(
        payload["variables"]["input"]["pullRequestReviewThreadId"],
        "T"
    );
    assert_eq!(payload["variables"]["input"]["body"], "text\n\" } @strange");
    assert!(!payload["query"].as_str().unwrap().contains("strange"));
    assert!(action.acknowledged("T", &json!({"data":{"change":{"comment":{"id":"C"}}}})));
    assert!(!action.acknowledged(
        "T",
        &json!({"errors":[{}],"data":{"change":{"comment":{"id":"C"}}}})
    ));
}

#[test]
fn resolve_and_reopen_require_the_expected_thread_and_state() {
    for (action, flag, op) in [
        (Action::Resolve, true, "resolveReviewThread"),
        (Action::Reopen, false, "unresolveReviewThread"),
    ] {
        let payload = action.payload("T");
        assert_eq!(payload["variables"]["input"]["threadId"], "T");
        assert!(payload["query"].as_str().unwrap().contains(op));
        let data = json!({"data":{"change":{"thread":{"id":"T","isResolved":flag}}}});
        assert!(action.acknowledged("T", &data));
        assert!(!action.acknowledged("wrong", &data));
        assert!(!action.acknowledged(
            "T",
            &json!({"data":{"change":{"thread":{"id":"T","isResolved":!flag}}}})
        ));
    }
}
#[tokio::test]
async fn explicit_credentials_need_no_active_account_lookup() {
    for name in ["GH_TOKEN", "GITHUB_TOKEN"] {
        let env = crate::procenv::InheritedEnv::from_pairs(vec![
            ("PATH".into(), "/no-gh-here".into()),
            (name.into(), "fixture".into()),
        ]);
        let scoped = bind(&GhCli::new(&env)).await.unwrap();
        assert!(scoped.env.iter().any(|(k, v)| k == name && v == "fixture"));
    }
}

#[tokio::test]
async fn failed_account_binding_does_not_expose_command_output() {
    use std::os::unix::fs::PermissionsExt;
    let tmp = tempfile::tempdir().unwrap();
    let script = tmp.path().join("gh");
    tokio::fs::write(
        &script,
        "#!/bin/sh\necho fixture-stdout\necho fixture-stderr >&2\nexit 1\n",
    )
    .await
    .unwrap();
    tokio::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o700))
        .await
        .unwrap();
    let env = crate::procenv::InheritedEnv::from_pairs(vec![("PATH".into(), tmp.path().into())]);
    let Err(error) = bind(&GhCli::new(&env)).await else {
        panic!("missing account was accepted")
    };
    assert!(!error.to_string().contains("fixture-"));
}
#[tokio::test]
async fn account_binding_disables_refresh_when_the_cli_supports_it() {
    use std::os::unix::fs::PermissionsExt;
    let tmp = tempfile::tempdir().unwrap();
    let script = tmp.path().join("gh");
    let fake = r#"#!/bin/sh
case "$*" in
  'auth token --help') echo '      --no-refresh[=true|false]   Do not refresh' ;;
  'auth token --hostname github.com --no-refresh') echo fixture ;;
  *) exit 1 ;;
esac
"#;
    tokio::fs::write(&script, fake).await.unwrap();
    tokio::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o700))
        .await
        .unwrap();
    let env = crate::procenv::InheritedEnv::from_pairs(vec![("PATH".into(), tmp.path().into())]);
    let scoped = bind(&GhCli::new(&env)).await.unwrap();
    assert!(
        scoped
            .env
            .iter()
            .any(|(k, v)| k == "GH_TOKEN" && v == "fixture")
    );
}
