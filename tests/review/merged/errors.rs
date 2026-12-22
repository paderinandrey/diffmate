use super::{fixture, route};
use crate::{
    support::sandbox::Sandbox,
    tracer::{count, database, review},
};
use serde_json::json;

#[test]
fn empty_range_and_mismatched_head_are_refused() {
    for different in [false, true] {
        let (s, base, head) = fixture("merge");
        if different {
            route(&s, &"a".repeat(40), json!(base));
        } else {
            route(&s, &head, json!(head));
        }
        let result = review(&s);
        assert!(!result.status.success());
        assert!(s.claude.run_calls().is_empty());
        assert_eq!(count(&database(&s), "SELECT count(*) FROM drafts"), 0);
    }
}

#[test]
fn a_distinct_commit_with_identical_files_cannot_produce_a_clean_review() {
    let s = Sandbox::new();
    let up = s.upstream("o", "r");
    let base = up.commit(&[("a.rs", "before")], "base");
    up.push_branch("main");
    up.commit(&[("a.rs", "interim")], "first");
    let head = up.commit(&[("a.rs", "before")], "restore");
    up.git(&[
        "push",
        "-q",
        up.bare.to_str().unwrap(),
        "HEAD:refs/pull/1/head",
    ]);
    route(&s, &head, json!(base));
    let out = review(&s);
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("original patch is empty"),
        "{out:?}"
    );
    assert!(s.claude.calls().is_empty());
}

#[test]
fn original_base_tip_can_differ_from_the_merge_base_without_a_live_branch() {
    let s = Sandbox::new();
    let up = s.upstream("o", "r");
    let common = up.commit(&[("lib.rs", "before")], "common");
    up.push_branch("main");
    let head = up.pr_head(1, "main", &[("lib.rs", "after")]);
    let tip = up.commit(&[("other", "unrelated")], "advance");
    up.git(&["merge", "--no-ff", "-m", "merge", &head]);
    up.push_branch("archive");
    up.git(&[
        "--git-dir",
        up.bare.to_str().unwrap(),
        "update-ref",
        "-d",
        "refs/heads/main",
    ]);
    route(&s, &head, json!(tip));
    let out = review(&s);
    assert!(out.status.success(), "{out:?}");
    let pair: (String, String) = database(&s)
        .query_row("SELECT merge_base_sha,base_tip_sha FROM runs", [], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .unwrap();
    assert_eq!(pair, (common, tip));
}
