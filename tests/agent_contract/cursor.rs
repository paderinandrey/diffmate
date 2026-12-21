use super::failed_run;
use crate::support::{
    fake_claude::{finding_json, output_json},
    sandbox::Sandbox,
};
use crate::tracer::{count, database, review, with_pr};
use serde_json::{Value, json};
use std::fs;

fn configure(sandbox: &Sandbox, mode: &str) {
    let dir = sandbox.home.join(".config/diffmate");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("config.toml"),
        format!("grok_output = \"{mode}\"\n"),
    )
    .unwrap();
}

fn result(text: &str) -> String {
    json!({"type":"result","subtype":"success","is_error":false,"result":text,
        "duration_ms":42,"total_cost_usd":0.0})
    .to_string()
}

#[test]
fn cursor_review_uses_one_call_and_stores_only_the_checked_document() {
    let sandbox = Sandbox::new();
    with_pr(&sandbox);
    configure(&sandbox, "cursor");
    let finding = finding_json(Some("a.rs"), None, None, "high", "Wrong index", "Explain");
    let body = output_json(&[finding], None, &[]);
    let stdout = format!(
        "{}\n{}\n",
        json!({"type":"assistant","message":"ignored"}),
        result(&body)
    );
    sandbox.claude.set_run(&stdout, 0);
    let output = review(&sandbox);
    assert!(output.status.success(), "{output:?}");
    let calls = sandbox.claude.run_calls();
    assert_eq!(calls.len(), 1);
    let args = &calls[0].argv;
    assert!(
        !args
            .iter()
            .any(|arg| arg == "--json-schema" || arg.contains("$defs"))
    );
    for flag in [
        "--sandbox",
        "read-only",
        "dontAsk",
        "--disable-web-search",
        "--no-subagents",
        "streaming-messages-json",
    ] {
        assert!(args.iter().any(|a| a == flag), "{flag}");
    }
    let db = database(&sandbox);
    let raw: String = db
        .query_row("SELECT original_output FROM drafts", [], |row| row.get(0))
        .unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&raw).unwrap(),
        serde_json::from_str::<Value>(&body).unwrap()
    );
    assert_eq!(count(&db, "SELECT count(*) FROM findings"), 1);
    assert_eq!(count(&db, "SELECT duration_ms FROM runs"), 42);
}

#[test]
fn cursor_rejects_prose_without_turning_it_into_an_empty_review() {
    let sandbox = Sandbox::new();
    with_pr(&sandbox);
    configure(&sandbox, "cursor");
    sandbox.claude.set_run(&result("Looks good to me"), 0);
    assert!(!review(&sandbox).status.success());
    assert_eq!(failed_run(&sandbox).0, "invalid_output");
    assert_eq!(count(&database(&sandbox), "SELECT count(*) FROM drafts"), 0);
    assert_eq!(sandbox.claude.run_calls().len(), 1);
}

#[test]
fn native_never_uses_result_as_a_fallback() {
    let sandbox = Sandbox::new();
    with_pr(&sandbox);
    sandbox
        .claude
        .set_run(&result(&output_json(&[], None, &[])), 0);
    assert!(!review(&sandbox).status.success());
    assert_eq!(failed_run(&sandbox).0, "invalid_output");
    assert_eq!(sandbox.claude.run_calls().len(), 1);
}
