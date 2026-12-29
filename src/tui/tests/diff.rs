mod actions;
mod comparison;
mod files;
mod filters;
mod local;
mod navigation;
mod newline;
mod refresh;
mod search;
mod search_prompt;
mod source;
mod threads;
mod tree;
mod viewed;
mod writes;

use super::queue::{key, open, seed};
use crate::store::Store;
use crate::tui::run_scripted;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::KeyCode::{self, Char, Enter, Tab};
use serde_json::json;

const PATCH: &str = "diff --git a/src/old.rs b/src/a.rs\nrename from src/old.rs\nrename to src/a.rs\n--- a/src/old.rs\n+++ b/src/a.rs\n@@ -3,3 +3,3 @@\n fn total() {\n-    old_price();\n+    new_price();\n }\ndiff --git a/n.txt b/n.txt\n--- /dev/null\n+++ b/n.txt\n@@ -0,0 +1 @@\n+second file\n";

pub(super) async fn sample(store: &Store) {
    seed(store, 1).await;
    let threads = json!({"matched":true,"truncated":false,"items":[
        {"id":"A","path":"src/a.rs","line":4,"side":"RIGHT","resolved":false,"outdated":false,
        "comments":[{"author":"alice","body":"Please check rounding","created_at":"10:03"},
        {"author":"bob","body":"Follow-up reply","created_at":"10:04"}]},
        {"path":"src/a.rs","line":3,"side":"LEFT","resolved":true,"outdated":true,
        "comments":[{"author":"carol","body":"Earlier revision","created_at":"10:01"}]}
    ]})
    .to_string();
    store
        .call(move |db| {
            db.execute(
                "UPDATE drafts SET review_patch=?1, review_threads=?2",
                rusqlite::params![PATCH.as_bytes(), threads],
            )?;
            db.execute("UPDATE runs SET merge_base_sha=?1", ["a".repeat(40)])?;
            db.execute_batch(
                "UPDATE findings SET title='Check amount',body='Check quantity';
          INSERT INTO findings (id,run_id,draft_id,ordinal,severity,path,line,side,title,body)
          VALUES ('2',1,1,2,'medium','src/a.rs',4,'LEFT','Removed check','Keep validation'),
                 ('3',1,1,3,'low','src/a.rs',4,'RIGHT','Check tax','Include tax'),
                 ('4',1,1,4,'low',NULL,NULL,NULL,'Overview','General issue');",
            )
        })
        .await
        .unwrap();
}

pub(super) async fn show(store: &Store, codes: &[KeyCode], width: u16) -> String {
    let events: Vec<_> = codes.iter().copied().map(key).collect();
    run_scripted(store, &events, TestBackend::new(width, 30))
        .await
        .unwrap()
        .to_string()
}

#[tokio::test]
async fn activity_log_returns_to_the_same_diff_without_publishing() {
    let (_tmp, store) = open().await;
    sample(&store).await;
    let steps = [Enter, Tab, Char('.')];
    let before = show(&store, &steps, 110).await;
    let mut keys = steps.to_vec();
    keys.extend([Char('L'), Char('R'), Char('X'), Char('n'), Enter]);
    let log = show(&store, &keys, 110).await;
    assert!(log.contains("Activity Log"), "{log}");
    keys.push(KeyCode::Esc);
    assert_eq!(show(&store, &keys, 110).await, before);
    assert_eq!(
        super::queue::count(&store, "SELECT count(*) FROM thread_actions").await,
        0
    );
}

#[tokio::test]
async fn wide_view_aligns_the_list_and_patch_narrow_view_switches_panes() {
    let (_tmp, store) = open().await;
    sample(&store).await;
    let wide = show(&store, &[Enter], 165).await;
    for s in [
        "Check amount",
        "src/old.rs -> src/a.rs",
        "Unified",
        "old_price",
        "new_price",
        "AI LEFT",
        "AI RIGHT",
        "Check tax",
    ] {
        assert!(wide.contains(s), "{s} missing from {wide}");
    }
    assert!(!show(&store, &[Enter], 80).await.contains("new_price"));
    let split = show(&store, &[Enter, Tab, Char('v')], 100).await;
    assert!(
        split
            .lines()
            .any(|line| line.contains("old_price") && line.contains("new_price")),
        "{split}"
    );
    let narrow = show(&store, &[Enter, Tab, Char('v')], 60).await;
    assert!(narrow.contains("Unified (narrow)"), "{narrow}");
    let next = show(&store, &[Enter, Tab, Char('.')], 80).await;
    assert!(
        next.contains("second file") && !next.contains("new_price"),
        "{next}"
    );
}

#[tokio::test]
async fn older_drafts_keep_working_without_a_saved_diff() {
    let (_tmp, store) = open().await;
    seed(&store, 1).await;
    let text = show(&store, &[Enter, Tab], 120).await;
    assert!(text.contains("Diff unavailable") && text.contains("src/a.rs:4"));
}
