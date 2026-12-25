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
    assert!(view.query_hits("ONLY-EXPANDED").is_empty());
    assert!(view.query_hits("istanbul").is_empty());
    assert_eq!(view.query_hits("İstanbul").len(), 1);
    assert!(view.query_hits("->").is_empty());
    let price = view.query_hits("Price");
    assert_eq!(price.len(), 1);
    view.paired = true;
    let shown = draft();
    view.reveal_hit(&shown, &price[0]);
    assert!(view.expanded.is_none());
    assert!(view.paired);
    assert_eq!(view.horizontal, price[0].column.unwrap_or(0));
    let old_path = view.query_hits("src/old");
    view.horizontal = 4;
    view.reveal_hit(&shown, &old_path[0]);
    assert_eq!(view.horizontal, 0);
}
