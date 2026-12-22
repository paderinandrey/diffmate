use super::{Running, SCOPE, Sandbox, URL, config, query, search, search_hit, with_pr};
use crate::{process, read_until, spawn_watch};
use rustix::process::{Signal, kill_process};
use std::io::BufReader;

#[test]
fn other_author_is_never_enrolled() {
    let s = Sandbox::new();
    search(&s, "[]", &search_hit(false));
    let meta = crate::support::fake_gh::pr_view_json("o", "r", 1, "abc", "main", false);
    s.gh.route(
        &format!("pr view {URL}"),
        &meta.replace("fixture-author", "other"),
    );
    let mut watch = Running::spawn(&s);
    watch.wait_until(|_| {
        query(
            &s,
            "SELECT count(*) FROM poll_health WHERE success_at IS NOT NULL",
        ) == 1
    });
    watch.stop();
    assert_eq!(query(&s, "SELECT count(*) FROM targets"), 0);
    assert!(s.claude.calls().is_empty());
}

#[test]
fn own_search_is_opt_in_even_if_codex_can_access_the_repository() {
    let s = Sandbox::new();
    config(
        &s,
        "[review]\nmode='auto'\ncodex_model='test'\ncodex_repositories=['o/r']\n",
    );
    s.gh.route("search prs user-review-requested:@me", "[]");
    s.gh.route("search prs author:@me", &search_hit(false));
    let mut watch = Running::spawn(&s);
    watch.wait_until(|_| {
        query(
            &s,
            "SELECT count(*) FROM poll_health WHERE success_at IS NOT NULL",
        ) == 1
    });
    watch.stop();
    assert_eq!(s.gh.calls().len(), 1);
    assert_eq!(query(&s, "SELECT count(*) FROM targets"), 0);
}

#[test]
fn failed_own_search_does_not_block_a_direct_request() {
    let s = Sandbox::new();
    config(&s, SCOPE);
    with_pr(&s);
    s.gh.route("search prs user-review-requested:@me", &search_hit(false));
    s.gh.route_fail("search prs author:@me", "offline", 1);
    let mut watch = spawn_watch(&s);
    let mut reader = BufReader::new(watch.stderr.take().unwrap());
    read_until(&mut reader, "poll failed:");
    kill_process(process::pid(watch.id()), Signal::TERM).unwrap();
    assert!(watch.wait().unwrap().success());
    assert_eq!(
        query(&s, "SELECT count(*) FROM jobs WHERE origin='automatic'"),
        1
    );
    assert_eq!(
        query(
            &s,
            "SELECT count(*) FROM poll_health WHERE error_at IS NOT NULL AND success_at IS NULL"
        ),
        1
    );
}

#[test]
fn own_draft_is_visible_but_waits_for_ready() {
    let s = Sandbox::new();
    search(&s, "[]", &search_hit(true));
    let mut meta: serde_json::Value = serde_json::from_str(&crate::support::fake_gh::pr_view_json(
        "o", "r", 1, "abc", "main", false,
    ))
    .unwrap();
    meta["isDraft"] = true.into();
    s.gh.route(&format!("pr view {URL}"), &meta.to_string());
    let mut watch = Running::spawn(&s);
    watch.wait_until(|_| {
        query(
            &s,
            "SELECT count(*) FROM poll_health WHERE success_at IS NOT NULL",
        ) == 1
    });
    watch.stop();
    assert_eq!(
        query(&s, "SELECT count(*) FROM activity WHERE kind='own_draft'"),
        1
    );
    assert_eq!(query(&s, "SELECT count(*) FROM jobs"), 0);
    assert!(s.claude.calls().is_empty());
}
