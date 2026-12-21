use super::sync::{Running, query};
use crate::support::fake_codex::FakeCodex;
use crate::tracer::{URL, with_pr};

#[test]
fn watch_honors_the_explicit_override_on_a_manual_job() {
    let fake = FakeCodex::new();
    let s = &fake.0;
    with_pr(s);
    s.gh.route("search prs", "[]");
    let mut watch = Running::spawn(s);
    watch.wait_until(|_| {
        s.gh.calls()
            .iter()
            .any(|args| args.first().is_some_and(|s| s == "search"))
    });
    let out = s.run(&["review", URL, "--reviewer", "codex"]);
    watch.stop();
    assert!(out.status.success(), "{out:?}");
    assert!(s.claude.calls().is_empty());
    assert_eq!(
        query(
            s,
            "SELECT count(*) FROM jobs j JOIN runs r ON j.id=r.job_id WHERE j.reviewer_override='codex' AND r.reviewer='codex' AND r.state='succeeded'"
        ),
        1
    );
}

#[test]
fn watch_auto_selects_codex_for_the_fetched_revision() {
    let fake = FakeCodex::new();
    fake.attributed_pr();
    let s = &fake.0;
    let path = s.home.join(".config/diffmate/config.toml");
    let settings = std::fs::read_to_string(&path).unwrap();
    std::fs::write(path, format!("debounce_seconds=1\n{settings}")).unwrap();
    s.gh.route("search prs", &super::search_hit(false));
    let mut watch = Running::spawn(s);
    watch.wait_until(|_| {
        query(
            s,
            "SELECT count(*) FROM jobs WHERE state IN ('succeeded','failed')",
        ) == 1
    });
    watch.stop();
    assert_eq!(
        query(
            s,
            "SELECT count(*) FROM runs WHERE reviewer='codex' AND state='succeeded'"
        ),
        1
    );
    assert_eq!(
        fake.read("args").lines().filter(|x| *x == "exec").count(),
        1
    );
    assert!(s.claude.calls().is_empty());
}
