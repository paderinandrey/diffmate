use super::super::{count, database, process, read_until, spawn_watch, with_pr};
use super::{config, search_hit, seed_tracked};
use rustix::process::{Signal, kill_process};
use std::io::{BufReader, Read};

#[test]
fn a_ready_request_becomes_one_automatic_run() {
    let sandbox = crate::support::sandbox::Sandbox::new();
    config(
        &sandbox,
        "poll_interval_seconds = 60\ndebounce_seconds = 1\n",
    );
    with_pr(&sandbox);
    sandbox.gh.route("search prs", &search_hit(false));
    let mut child = spawn_watch(&sandbox);
    let mut reader = BufReader::new(child.stderr.take().unwrap());
    let _lines = read_until(&mut reader, "succeeded (no_findings)");
    kill_process(process::pid(child.id()), Signal::TERM).unwrap();
    assert!(child.wait().unwrap().success());
    let db = database(&sandbox);
    assert_eq!(
        count(
            &db,
            "SELECT count(*) FROM jobs WHERE state = 'succeeded' AND origin = 'automatic'"
        ),
        1
    );
    assert_eq!(count(&db, "SELECT count(*) FROM jobs"), 1);
    let events: String = db
        .query_row(
            "SELECT group_concat(kind,',') FROM (SELECT kind FROM activity ORDER BY id)",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(events, "requested,queued,preparing,started,ready");
    assert_eq!(
        count(
            &db,
            "SELECT requests FROM poll_health WHERE success_at IS NOT NULL"
        ),
        1
    );
    assert_eq!(
        count(
            &db,
            "SELECT count(*) FROM targets WHERE tracking = 'tracked' AND request_seen = 1"
        ),
        1
    );
    let search = sandbox
        .gh
        .calls()
        .into_iter()
        .find(|call| call.first().is_some_and(|arg| arg == "search"))
        .unwrap();
    assert!(search.iter().any(|arg| arg == "user-review-requested:@me"));
    assert!(search.iter().all(|arg| !arg.contains("review-requested=")));
    assert!(search.iter().any(|arg| arg == "--state=open"));
    assert!(search.iter().all(|arg| arg != "--draft"));
}

#[test]
fn a_failed_search_does_not_change_request_seen() {
    let sandbox = crate::support::sandbox::Sandbox::new();
    config(
        &sandbox,
        "poll_interval_seconds = 60\ndebounce_seconds = 1\n",
    );
    seed_tracked(&sandbox);
    sandbox.gh.route_fail("search prs", "offline", 1);
    let mut child = spawn_watch(&sandbox);
    let mut reader = BufReader::new(child.stderr.take().unwrap());
    let lines = read_until(&mut reader, "poll failed:");
    assert_eq!(lines.matches("poll failed:").count(), 1);
    kill_process(process::pid(child.id()), Signal::TERM).unwrap();
    assert!(child.wait().unwrap().success());
    let mut rest = String::new();
    reader.read_to_string(&mut rest).unwrap();
    assert_eq!(rest.matches("poll failed:").count(), 0, "{lines}{rest}");
    let db = database(&sandbox);
    assert_eq!(count(&db, "SELECT request_seen FROM targets"), 1);
    assert_eq!(
        count(
            &db,
            "SELECT count(*) FROM poll_health WHERE error_at IS NOT NULL AND error='GitHub search failed'"
        ),
        1
    );
    assert_eq!(
        count(
            &db,
            "SELECT count(*) FROM targets WHERE tracking = 'tracked'"
        ),
        1
    );
    assert!(
        sandbox
            .gh
            .calls()
            .iter()
            .all(|call| call.first().is_some_and(|arg| arg != "pr"))
    );
}
#[test]
fn automatic_cursor_review_uses_the_configured_output_contract() {
    use crate::support::fake_claude::output_json;
    let sandbox = crate::support::sandbox::Sandbox::new();
    config(
        &sandbox,
        "grok_output = \"cursor\"\npoll_interval_seconds = 60\ndebounce_seconds = 1\n",
    );
    with_pr(&sandbox);
    sandbox.gh.route("search prs", &search_hit(false));
    sandbox.claude.set_run(
        &serde_json::json!({
            "type":"result","subtype":"success","is_error":false,
            "result":output_json(&[],None,&[])
        })
        .to_string(),
        0,
    );
    let mut watch = super::sync::Running::spawn(&sandbox);
    watch.wait_until(|_| {
        super::sync::query(
            &sandbox,
            "SELECT count(*) FROM jobs WHERE state IN ('succeeded','failed')",
        ) == 1
    });
    watch.stop();
    let db = database(&sandbox);
    assert_eq!(
        count(
            &db,
            "SELECT count(*) FROM runs WHERE state='succeeded' AND result='no_findings'"
        ),
        1
    );
    assert_eq!(count(&db, "SELECT count(*) FROM drafts"), 1);
    let calls = sandbox.claude.run_calls();
    assert_eq!(calls.len(), 1);
    assert!(!calls[0].argv.iter().any(|a| a == "--json-schema"));
}
