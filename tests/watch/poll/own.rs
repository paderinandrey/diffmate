#[path = "own/discard.rs"]
mod discard;
#[path = "own/exclusions.rs"]
mod exclusions;
use super::super::{URL, with_pr};
use super::{
    config, search_hit,
    sync::{Running, query},
};
use crate::support::sandbox::Sandbox;

const SCOPE: &str = "debounce_seconds=1\n[review]\nown_repositories=['O/R']\n";

fn search(s: &Sandbox, direct: &str, own: &str) {
    config(s, SCOPE);
    s.gh.route("search prs user-review-requested:@me", direct);
    s.gh.route("search prs author:@me", own);
    s.gh.route("api user", r#"{"login":"Fixture-Author"}"#);
}

#[test]
fn own_open_pr_runs_once_and_does_not_count_as_a_direct_request() {
    let s = Sandbox::new();
    with_pr(&s);
    let mut list: serde_json::Value = serde_json::from_str(&search_hit(false)).unwrap();
    let mut foreign = list[0].clone();
    foreign["repository"]["nameWithOwner"] = "o/elsewhere".into();
    foreign["url"] = "https://github.com/o/elsewhere/pull/1".into();
    list.as_array_mut().unwrap().push(foreign);
    search(&s, "[]", &list.to_string());
    let mut watch = Running::spawn(&s);
    watch.wait_until(|_| {
        query(
            &s,
            "SELECT count(*) FROM jobs WHERE state IN ('succeeded','failed')",
        ) == 1
    });
    watch.stop();
    assert_eq!(
        query(
            &s,
            "SELECT count(*) FROM targets WHERE tracking='tracked' AND own_author IS NOT NULL"
        ),
        1
    );
    assert_eq!(
        query(&s, "SELECT count(*) FROM activity WHERE kind='own'"),
        1
    );
    assert_eq!(query(&s, "SELECT requests FROM poll_health"), 0);
    assert_eq!(s.claude.run_calls().len(), 1);
    let calls = s.gh.calls();
    let search = calls
        .iter()
        .find(|call| call.iter().any(|arg| arg == "author:@me"))
        .unwrap();
    assert!(search.windows(2).any(|p| p == ["--repo", "o/r"]));
    assert!(!calls.iter().flatten().any(|arg| arg.contains("elsewhere")));
    assert_eq!(query(&s, "SELECT count(*) FROM publications"), 0);
}

#[test]
fn direct_request_wins_when_sources_overlap() {
    let s = Sandbox::new();
    with_pr(&s);
    let hit = search_hit(false);
    search(&s, &hit, &hit);
    let mut watch = Running::spawn(&s);
    watch.wait_until(|_| {
        query(
            &s,
            "SELECT count(*) FROM jobs WHERE state IN ('succeeded','failed')",
        ) == 1
    });
    watch.stop();
    assert_eq!(query(&s, "SELECT count(*) FROM jobs"), 1);
    assert_eq!(
        query(&s, "SELECT count(*) FROM activity WHERE kind='requested'"),
        1
    );
    assert_eq!(
        query(
            &s,
            "SELECT count(*) FROM targets WHERE own_author IS NOT NULL"
        ),
        0
    );
    assert_eq!(query(&s, "SELECT requests FROM poll_health"), 1);
}
