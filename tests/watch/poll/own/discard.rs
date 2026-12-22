use super::super::{seed_tracked, sync};
use super::{Running, Sandbox, query, search};

#[test]
fn own_pr_discard_checks_for_closure_without_reenrolling() {
    for state in ["OPEN", "MERGED", "CLOSED"] {
        let s = Sandbox::new();
        seed_tracked(&s);
        let db = rusqlite::Connection::open(s.db_path()).unwrap();
        db.execute(
            "UPDATE targets SET tracking='untracked', own_author='fixture-author'",
            [],
        )
        .unwrap();
        drop(db);
        search(&s, "[]", "[]");
        s.gh.route("pr view", &sync::view("new-head", state, false));
        let mut watch = Running::spawn(&s);
        watch.wait_until(|_| {
            query(
                &s,
                "SELECT count(*) FROM poll_health WHERE success_at IS NOT NULL",
            ) == 1
        });
        watch.stop();
        assert_eq!(sync::calls(&s, "pr"), 1);
        assert_eq!(
            query(
                &s,
                "SELECT count(*) FROM targets WHERE tracking='untracked'"
            ),
            1
        );
        assert_eq!(
            query(&s, "SELECT request_seen FROM targets"),
            i64::from(state == "OPEN")
        );
        assert_eq!(query(&s, "SELECT count(*) FROM jobs"), 0);
        assert!(s.claude.calls().is_empty());
    }
}
