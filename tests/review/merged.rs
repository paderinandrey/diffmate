#[path = "merged/errors.rs"]
mod errors;
use crate::support::{fake_gh::pr_view_json, sandbox::Sandbox};
use crate::tracer::{URL, count, database, review};
use serde_json::{Value, json};

fn fixture(strategy: &str) -> (Sandbox, String, String) {
    let sandbox = Sandbox::new();
    let up = sandbox.upstream("o", "r");
    let base = up.commit(&[("a.rs", "old\n"), ("REVIEW.md", "old rules")], "base");
    up.push_branch("main");
    let head = up.pr_head(
        1,
        "main",
        &[("a.rs", "changed\n"), ("REVIEW.md", "new rules")],
    );
    up.commit(&[("unrelated", "main only")], "advance main");
    match strategy {
        "merge" => {
            up.git(&["merge", "--no-ff", "-m", "merge", &head]);
        }
        "squash" => {
            up.git(&["merge", "--squash", &head]);
            up.git(&["commit", "-m", "squash"]);
        }
        "rebase" => {
            up.git(&["cherry-pick", &head]);
        }
        _ => unreachable!(),
    }
    up.commit(&[("after", "later")], "another change");
    up.push_branch("main");
    (sandbox, base, head)
}

fn route(s: &Sandbox, head: &str, base: Value) {
    let mut meta: Value =
        serde_json::from_str(&pr_view_json("o", "r", 1, head, "main", false)).unwrap();
    meta["state"] = json!("MERGED");
    meta["baseRefOid"] = base;
    s.gh.route(&format!("pr view {URL}"), &meta.to_string());
}

#[test]
fn merged_review_keeps_the_original_range_and_skips_empty_cache_entries() {
    for strategy in ["merge", "squash", "rebase"] {
        let (s, base, head) = fixture(strategy);
        route(&s, &head, json!(base));
        let out = review(&s);
        assert!(out.status.success(), "{out:?}");
        let db = database(&s);
        let (sha,origin,patch):(String,String,Vec<u8>)=db.query_row("SELECT r.merge_base_sha,r.base_tip_sha,d.review_patch FROM runs r JOIN drafts d ON d.run_id=r.id",[],|row|Ok((row.get(0)?,row.get(1)?,row.get(2)?))).unwrap();
        assert_eq!((sha, origin), (base.clone(), base));
        let diff = String::from_utf8(patch).unwrap();
        assert!(
            diff.contains("+changed")
                && !diff.contains("unrelated")
                && !diff.contains("another change"),
            "{diff}"
        );
        assert!(review(&s).status.success());
        assert_eq!(s.claude.run_calls().len(), 1);
        let write = rusqlite::Connection::open(s.db_path()).unwrap();
        write
            .execute("UPDATE drafts SET review_patch=X''", [])
            .unwrap();
        assert!(review(&s).status.success());
        assert_eq!(s.claude.run_calls().len(), 2);
        assert_eq!(count(&db, "SELECT count(*) FROM drafts"), 2);
    }
}

#[test]
fn missing_or_invalid_base_never_starts_review() {
    for base in [Value::Null, json!("--mirror"), json!("a".repeat(40))] {
        let (s, _, head) = fixture("merge");
        route(&s, &head, base);
        let out = review(&s);
        assert!(!out.status.success(), "{out:?}");
        assert!(s.claude.run_calls().is_empty());
        assert_eq!(count(&database(&s), "SELECT count(*) FROM drafts"), 0);
    }
}
