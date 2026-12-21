use super::failed_run;
use crate::support::fake_claude::{finding_json, output_json, success_envelope};
use crate::support::sandbox::Sandbox;
use crate::tracer::{count, database, review, with_pr};
use std::os::unix::fs::DirBuilderExt;

#[test]
fn error_envelope_with_exit_zero_is_failed() {
    let sandbox = Sandbox::new();
    with_pr(&sandbox);
    let envelope = include_str!("../fixtures/claude/error-max-turns.stdout");
    sandbox.claude.set_run(envelope, 0);

    let output = review(&sandbox);

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("failed (agent_error)"), "{stderr}");
    let stdout = String::from_utf8_lossy(&output.stdout).to_lowercase();
    assert!(!stdout.contains("no_findings") && !stdout.contains("no findings"));
    let (kind, detail) = failed_run(&sandbox);
    assert_eq!(kind, "agent_error");
    assert!(detail.contains("error_max_turns"), "{detail}");
    assert_eq!(count(&database(&sandbox), "SELECT count(*) FROM drafts"), 0);
}

#[test]
fn status_disagreement_is_invalid_output() {
    let sandbox = Sandbox::new();
    with_pr(&sandbox);
    let finding = finding_json(Some("src/lib.rs"), Some(3), Some("RIGHT"), "high", "T", "B");
    let json = output_json(&[finding], None, &[]);
    let wrong = json.replace("\"status\":\"findings\"", "\"status\":\"no_findings\"");
    assert_ne!(wrong, json);
    sandbox.claude.set_run(&success_envelope(&wrong), 0);

    let output = review(&sandbox);

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("failed (invalid_output)"), "{stderr}");
    assert_eq!(output.stdout, Vec::<u8>::new());
    let (kind, detail) = failed_run(&sandbox);
    assert_eq!(kind, "invalid_output");
    assert!(detail.contains("status disagrees"), "{detail}");
    assert_eq!(count(&database(&sandbox), "SELECT count(*) FROM drafts"), 0);
}

#[test]
fn doctor_reports_the_last_cursor_schema_rejection_without_sending_a_prompt() {
    let sandbox = Sandbox::new();
    with_pr(&sandbox);
    let response = serde_json::json!({
        "type":"result","subtype":"error_during_execution","is_error":true,
        "errors":["outputSchema (--json-schema) does not apply to Cursor-managed inference, more details"]
    });
    sandbox.claude.set_run(&response.to_string(), 1);
    assert!(!review(&sandbox).status.success());
    sandbox.gh.route("auth status", "logged in\n");
    let result = sandbox.run(&["doctor"]);
    let text = String::from_utf8(result.stdout).unwrap();
    assert!(
        text.contains("Cursor") && text.contains("--json-schema"),
        "{text}"
    );
    assert!(!text.contains("more details"));
    assert_eq!(sandbox.claude.run_calls().len(), 1);
}
#[test]
fn doctor_checks_the_selected_contract_without_running_a_review() {
    let sandbox = Sandbox::new();
    let dir = sandbox.home.join(".config/diffmate");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("config.toml"), "grok_output = \"cursor\"\n").unwrap();
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(sandbox.state_dir())
        .unwrap();
    std::fs::write(sandbox.state_dir().join("runner.lock"), "watch\n").unwrap();
    sandbox.gh.route("auth status", "logged in\n");
    let help = "--single --tools --disallowed-tools --disable-web-search --no-subagents --sandbox --permission-mode --output-format --rules";
    sandbox.claude.set_help(help, 0);
    let doctor = sandbox.run(&["doctor"]);
    assert!(doctor.status.success(), "{doctor:?}");
    assert!(String::from_utf8_lossy(&doctor.stdout).contains("cursor"));
    assert!(sandbox.claude.run_calls().is_empty());
}
