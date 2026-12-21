use super::{FakeCodex, URL, count, database, review, with_pr};

#[test]
fn auto_uses_only_codex_for_claude_commits_and_isolates_the_process() {
    let fake = FakeCodex::new();
    fake.attributed_pr();
    let s = &fake.0;
    let out = s
        .diffmate()
        .args(["review", URL])
        .env("GH_TOKEN", "no-github")
        .env("XAI_API_KEY", "no-grok")
        .env("CODEX_HOME", "no-host")
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(s.claude.calls().is_empty());
    let args = fake.read("args");
    for flag in [
        "--ephemeral",
        "--ignore-user-config",
        "--ignore-rules",
        "--no-subagents",
        "--sandbox\nread-only",
        "--disable\nshell_tool",
        "--disable\napps",
        "--disable\nplugins\n--disable\nhooks",
        "--model\nchosen-model",
        "--output-schema\nschema.json",
        "web_search=\"disabled\"",
    ] {
        assert!(args.contains(flag), "{flag}");
    }
    assert!(fake.read("cwd").trim().ends_with("/prompt"));
    assert!(fake.read("prompt").contains("fn change()"));
    assert!(!args.contains("fn change()"));
    let env = fake.read("env");
    assert!(!env.contains("no-github") && !env.contains("no-grok") && !env.contains("no-host"));
    assert_eq!(
        count(
            &database(s),
            "SELECT count(*) FROM runs WHERE state='succeeded' AND reviewer='codex' AND reviewer_model='chosen-model' AND reviewer_reason='auto: Claude co-author' AND duration_ms IS NOT NULL"
        ),
        1
    );
    assert!(review(s).status.success());
    assert_eq!(
        fake.read("args").lines().filter(|x| *x == "exec").count(),
        1
    );
}

#[test]
fn disallowed_explicit_reviewer_sends_nothing() {
    let fake = FakeCodex::new();
    fake.configure("grok", "elsewhere/r");
    let s = &fake.0;
    with_pr(s);
    let out = s.run(&["review", URL, "--reviewer", "codex"]);
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("allowed repository"),
        "{out:?}"
    );
    assert!(s.claude.calls().is_empty());
    assert!(!s.root.join("args").exists());
}

#[test]
fn failure_never_forwards_to_grok() {
    let fake = FakeCodex::new();
    fake.response("not a document");
    let s = &fake.0;
    with_pr(s);
    let out = s.run(&["review", URL, "--reviewer", "codex"]);
    assert!(!out.status.success(), "{out:?}");
    assert_eq!(super::super::failed_run(s).0, "invalid_output");
    assert!(s.claude.calls().is_empty());
    assert_eq!(count(&database(s), "SELECT count(*) FROM drafts"), 0);
}

#[test]
fn manual_override_has_its_own_cache() {
    let fake = FakeCodex::new();
    fake.configure("codex", "o/r");
    let s = &fake.0;
    with_pr(s);
    assert!(review(s).status.success());
    let out = s.run(&["review", URL, "--reviewer", "grok"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(s.claude.run_calls().len(), 1);
    assert_eq!(
        count(
            &database(s),
            "SELECT count(*) FROM runs WHERE reviewer='grok' AND reviewer_reason='manual'"
        ),
        1
    );
}
