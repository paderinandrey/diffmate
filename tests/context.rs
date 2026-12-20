#[path = "context/helpers.rs"]
mod helpers;
mod support;
#[allow(dead_code)]
mod tracer;

use helpers::{
    CHECK_RUNS, add_github_routes, assert_read_only, captured, finding, read, set_output,
};
use serde_json::Value;
use support::sandbox::Sandbox;
use tracer::{count, database, review, with_pr};

#[test]
fn context_files_hold_pr_data_discussion_and_ci() {
    let sandbox = Sandbox::new();
    with_pr(&sandbox);
    add_github_routes(&sandbox);

    let output = review(&sandbox);

    assert!(output.status.success(), "{output:?}");
    let context = captured(&sandbox, 0);
    assert!(read(&context, "pr.md").contains("Title: Fixture PR"));
    let discussion = read(&context, "discussion.md");
    assert!(discussion.contains("alice") && discussion.contains("Please check the bound."));
    assert!(
        discussion.contains("### src/lib.rs:3 [resolved]"),
        "{discussion}"
    );
    let ci = read(&context, "ci.md");
    assert!(
        ci.contains("- build: completed, failure\n- lint: completed, success"),
        "{ci}"
    );
    assert!(
        ci.contains("src/lib.rs:3 [failure] mismatched types"),
        "{ci}"
    );
    let previous: Value = serde_json::from_str(&read(&context, "previous.json")).unwrap();
    assert_eq!(previous["available"], false);
}

#[test]
fn the_reviewed_patch_and_thread_snapshot_survive_cleanup() {
    let sandbox = Sandbox::new();
    let (_, head) = with_pr(&sandbox);
    let mut data: Value = serde_json::from_str(&helpers::discussion_json()).unwrap();
    let pull = &mut data["data"]["repository"]["pullRequest"];
    pull["headRefOid"] = head.into();
    pull["reviewThreads"]["nodes"][0]["diffSide"] = "RIGHT".into();
    sandbox.gh.route(helpers::GRAPHQL, &data.to_string());
    sandbox.gh.route(CHECK_RUNS, &helpers::check_runs_json());
    sandbox
        .gh
        .route(helpers::ANNOTATIONS, helpers::ANNOTATIONS_JSON);
    let output = review(&sandbox);
    assert!(output.status.success(), "{output:?}");
    let (bytes, threads): (Vec<u8>, String) = database(&sandbox)
        .query_row(
            "SELECT review_patch, review_threads FROM drafts WHERE id=1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(bytes, read(&captured(&sandbox, 0), "diff.patch").as_bytes());
    assert!(!sandbox.cache_dir().join("runs/1/worktree").exists());
    let saved: Value = serde_json::from_str(&threads).unwrap();
    assert_eq!(saved["matched"], true);
    assert_eq!(saved["items"][0]["side"], "RIGHT");
    assert_eq!(saved["items"][0]["resolved"], true);
    assert_eq!(saved["items"][0]["comments"][0]["author"], "bob");
    assert_read_only(&sandbox.gh.calls());
}

#[test]
fn annotation_pages_in_agent_context_distinguish_complete_and_truncated() {
    for (returned, total, truncated) in [(50, None, false), (51, None, true), (50, Some(51), true)]
    {
        let sandbox = Sandbox::new();
        with_pr(&sandbox);
        let check = serde_json::json!({
            "id": 77, "name": "lint", "status": "completed", "conclusion": "failure",
            "output": {"annotations_count": total}
        });
        let checks = serde_json::json!({"total_count": 1, "check_runs": [check]});
        sandbox.gh.route(CHECK_RUNS, &checks.to_string());
        let page: Vec<_> = (1..=returned)
            .map(|line| serde_json::json!({"path": "src/a.rs", "start_line": line}))
            .collect();
        sandbox.gh.route(
            "api repos/o/r/check-runs/77/annotations?per_page=51",
            &serde_json::to_string(&page).unwrap(),
        );

        let output = review(&sandbox);
        assert!(output.status.success(), "{output:?}");
        let ci = read(&captured(&sandbox, 0), "ci.md");
        assert_eq!(ci.starts_with("TRUNCATED: ci.md:"), truncated, "{ci}");
        assert_eq!(ci.matches("src/a.rs:").count(), 50, "{ci}");
        assert!(ci.contains("src/a.rs:50 [notice]"), "{ci}");
        assert!(!ci.contains("src/a.rs:51 "), "{ci}");
    }
}

#[test]
fn ci_unavailable_is_written_as_unknown() {
    let sandbox = Sandbox::new();
    with_pr(&sandbox);
    sandbox.gh.route_fail(CHECK_RUNS, "HTTP 502", 1);

    let output = review(&sandbox);

    assert!(output.status.success(), "{output:?}");
    let ci = read(&captured(&sandbox, 0), "ci.md");
    assert!(ci.starts_with("CI status unknown: "), "{ci}");
    assert!(!ci.to_lowercase().contains("passing"));
}

#[test]
fn previous_json_lists_earlier_findings() {
    let sandbox = Sandbox::new();
    with_pr(&sandbox);
    set_output(&sandbox, finding("\"previous_finding_id\":null"));
    assert!(review(&sandbox).status.success());
    set_output(&sandbox, finding("\"previous_finding_id\":\"1.1\""));

    let second = sandbox.run(&["review", tracer::URL, "--force"]);

    let stderr = String::from_utf8_lossy(&second.stderr);
    assert!(
        second.status.success() && !stderr.contains("warning:"),
        "{stderr}"
    );
    let previous: Value =
        serde_json::from_str(&read(&captured(&sandbox, 1), "previous.json")).unwrap();
    assert_eq!(previous["available"], true);
    assert_eq!(previous["findings"][0]["id"], "1.1");
    assert_eq!(previous["findings"][0]["decision"], "undecided");
    assert_eq!(previous["findings"][0]["thread_status"], "unknown");
    let db = database(&sandbox);
    let sql = "SELECT previous_finding_id FROM findings WHERE id = '2.1'";
    let linked: String = db.query_row(sql, [], |row| row.get(0)).unwrap();
    assert_eq!(linked, "1.1");
    assert_eq!(count(&db, "SELECT count(*) FROM findings"), 2);
}

#[test]
fn gh_calls_are_read_only() {
    let sandbox = Sandbox::new();
    with_pr(&sandbox);
    add_github_routes(&sandbox);

    let output = review(&sandbox);

    assert!(output.status.success(), "{output:?}");
    assert_read_only(&sandbox.gh.calls());
}
