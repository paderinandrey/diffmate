use crate::support::fake_codex::FakeCodex;
use crate::tracer::{URL, count, database, review, with_pr};
use std::fs;

#[path = "codex/policy.rs"]
mod policy;

#[test]
fn doctor_checks_the_cli_without_sending_input() {
    let fake = FakeCodex::new();
    fake.configure("codex", "o/r");
    let s = &fake.0;
    s.gh.route("auth status", "authenticated\n");
    let output = s.run(&["doctor"]);
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("codex: ok"), "{text}");
    assert!(s.claude.calls().is_empty());
    assert!(!s.root.join("args").exists());
    assert!(!s.db_path().exists());
}

#[test]
fn denied_auto_destination_stays_on_grok() {
    let fake = FakeCodex::new();
    fake.attributed_pr();
    fake.configure("auto", "o/elsewhere");
    let s = &fake.0;
    let result = review(s);
    assert!(result.status.success(), "{result:?}");
    assert!(!s.root.join("args").exists());
    assert_eq!(s.claude.run_calls().len(), 1);
    let status = s.run(&["status"]);
    let text = String::from_utf8_lossy(&status.stdout);
    assert!(text.contains("auto: Codex not enabled"), "{text}");
}

#[test]
fn changing_models_never_reuses_a_different_review() {
    let fake = FakeCodex::new();
    let s = &fake.0;
    with_pr(s);
    let run = || s.run(&["review", URL, "--reviewer", "codex"]);
    let first = run();
    assert!(first.status.success(), "{first:?}");
    assert!(String::from_utf8_lossy(&first.stderr).contains("Codex (chosen-model)"));
    let path = s.home.join(".config/diffmate/config.toml");
    let config = fs::read_to_string(&path)
        .unwrap()
        .replace("chosen-model", "another-model");
    fs::write(&path, config).unwrap();
    assert!(run().status.success());
    assert_eq!(
        count(
            &database(s),
            "SELECT count(DISTINCT reviewer_model) FROM runs"
        ),
        2
    );
}

#[test]
fn preflight_rejects_an_incompatible_cli() {
    let fake = FakeCodex::new();
    let s = &fake.0;
    with_pr(s);
    crate::support::write_executable(
        &s.bin.join("codex"),
        "#!/bin/sh\necho 'codex-cli 0.178.0'\n",
    );
    let out = s.run(&["review", URL, "--reviewer", "codex"]);
    assert!(!out.status.success());
    assert_eq!(super::failed_run(s).0, "cli_error");
    assert!(s.claude.calls().is_empty());
}
