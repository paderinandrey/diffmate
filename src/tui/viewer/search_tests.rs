#[path = "search_cursor_tests.rs"]
mod cursor;

use super::super::Viewer;
use super::super::file::{File, Source};
use crate::pr_url::PrRef;
use crate::store::patch::Patch;
use crate::store::status::DraftView;
use ratatui::text::Line;

fn draft() -> DraftView {
    DraftView {
        reviewer: None,
        id: 1,
        head: "h".into(),
        diff_truncated: false,
        findings: Vec::new(),
        limitation: None,
        future: Vec::new(),
        included: false,
        freshness: String::new(),
    }
}

fn viewer(patch: &str) -> Viewer {
    Viewer::build(
        Patch {
            bytes: patch.as_bytes().to_vec(),
            head: "h".into(),
            base: "b".into(),
            pr: PrRef {
                owner: "o".into(),
                repo: "r".into(),
                number: 1,
            },
            threads: None,
        },
        false,
    )
}

#[test]
fn diff_search_matches_saved_patch_only() {
    let patch = "\
diff --git a/src/old.rs b/src/a.rs
rename from src/old.rs
rename to src/a.rs
--- a/src/old.rs
+++ b/src/a.rs
@@ -1 +1 @@
-    old_price
+    İstanbul
diff --git a/n.txt b/n.txt
--- /dev/null
+++ b/n.txt
@@ -0,0 +1 @@
+second file
";
    let mut view = viewer(patch);
    view.expanded = Some(File {
        name: "x".into(),
        old: None,
        new: Some("x".into()),
        rows: vec![Source {
            left: None,
            right: Some(1),
            code: Line::raw("ONLY-EXPANDED"),
            no_newline: false,
        }],
    });
    let anchor = view.query_place();
    assert!(view.query_hits("ONLY-EXPANDED", anchor).is_none());
    assert!(view.query_hits("istanbul", anchor).is_none());
    assert_eq!(
        view.query_hits("İstanbul", anchor).unwrap().counter(),
        "1 of 1"
    );
    assert!(view.query_hits("->", anchor).is_none());
    let price = view.query_hits("Price", anchor).unwrap();
    assert_eq!(price.counter(), "1 of 1");
    view.paired = true;
    let shown = draft();
    view.reveal_hit(&shown, &price);
    assert!(view.expanded.is_none());
    assert!(view.paired);
    assert_eq!(view.horizontal, 8);
    let old_path = view.query_hits("src/old", anchor).unwrap();
    view.horizontal = 4;
    view.reveal_hit(&shown, &old_path);
    assert_eq!(view.horizontal, 0);
}

#[test]
fn diff_search_steps_from_manual_moves_and_wraps_in_tree_order() {
    use ratatui::crossterm::event::KeyCode::{End, Home};

    let mut view = viewer(
        "diff --git a/z b/z\n--- a/z\n+++ b/z\n@@ -1,4 +1,4 @@\n first hit\n gap\n last hit\n end\n\
         diff --git a/a b/a\n--- a/a\n+++ b/a\n@@ -1 +1 @@\n other hit\n",
    );
    let shown = draft();
    view.rebuild(&shown);
    let mut hits = view.query_hits("hit", view.query_place()).unwrap();
    view.reveal_hit(&shown, &hits);
    assert_eq!((view.file, view.cursor), (0, 1));
    assert_eq!(hits.counter(), "2 of 3");

    view.navigate(End, &shown);
    hits.advance(&view, true);
    view.reveal_hit(&shown, &hits);
    assert_eq!((view.file, view.cursor), (0, 3));
    view.navigate(Home, &shown);
    hits.advance(&view, false);
    view.reveal_hit(&shown, &hits);
    assert_eq!((view.file, view.cursor), (0, 1));

    for (reverse, expected) in [(true, (1, 1)), (true, (0, 3)), (false, (1, 1))] {
        hits.advance(&view, reverse);
        view.reveal_hit(&shown, &hits);
        assert_eq!((view.file, view.cursor), expected);
    }
}

#[test]
fn diff_search_keeps_path_header_and_paired_hits_distinct() {
    let mut view = viewer(
        "diff --git a/hit b/hit\n--- a/hit\n+++ b/hit\n@@ -1 +1 @@ hit\n-hit hit\n+also hit\n",
    );
    let shown = draft();
    view.paired = true;
    view.resize(&shown, 100);
    let mut hits = view.query_hits("hit", view.query_place()).unwrap();
    for (counter, row, column) in [
        ("3 of 4", 1, 0),
        ("4 of 4", 1, 5),
        ("1 of 4", 0, 0),
        ("2 of 4", 0, 12),
    ] {
        view.reveal_hit(&shown, &hits);
        assert_eq!(hits.counter(), counter);
        assert_eq!((view.cursor, view.horizontal), (row, column));
        hits.advance(&view, false);
    }
}
