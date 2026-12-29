use super::{PATCH, open, sample, show};
use crate::store::{
    Store,
    records::{DraftRecord, Metrics, ReviewData},
};
use ratatui::crossterm::event::KeyCode::{Char, Enter, Tab, Up};

async fn review(store: &Store, patch: &str) {
    let (job, run) = store.call(|db| {
        db.execute("INSERT INTO jobs(kind,target_id,state,enqueued_by_pid,enqueued_by_started_at,created_at,updated_at)
                    VALUES('review',1,'running',1,0,0,0)", [])?;
        let job = db.last_insert_rowid();
        db.execute("INSERT INTO runs(target_id,job_id,state,head_sha,merge_base_sha,base_tip_sha,base_ref,created_at)
                    VALUES(1,?1,'running','next','base','base','main',0)", [job])?;
        Ok((job, db.last_insert_rowid()))
    }).await.unwrap();
    let draft = DraftRecord {
        original_output: serde_json::json!({}),
        limitation: None,
        future_improvements: vec![],
        findings: vec![],
        review: Some(ReviewData {
            patch: patch.as_bytes().to_vec(),
            threads: None,
        }),
    };
    store
        .finish_succeeded(run, job, draft, vec![], Metrics::default())
        .await
        .unwrap();
    store.set_known_head(1, "next").await.unwrap();
}

#[tokio::test]
async fn viewed_marks_follow_unchanged_files_across_a_push_and_reordering() {
    let (_dir, store) = open().await;
    sample(&store).await;
    let mark = Char('V');
    show(&store, &[Enter, Tab, mark, Char('.'), mark], 96).await;
    let reopened = show(&store, &[Enter, Char('f')], 96).await;
    assert!(reopened.contains("2 viewed"), "{reopened}");
    let second = PATCH.find("diff --git a/n.txt").unwrap();
    let next = format!(
        "{}{}",
        &PATCH[second..],
        PATCH[..second].replace("new_price", "again")
    );
    review(&store, &next).await;
    let tree = show(&store, &[Enter, Char('f')], 96).await;
    assert!(
        tree.contains("1 viewed") && tree.contains("x n.txt"),
        "{tree}"
    );
    let changed = show(&store, &[Enter, Tab, Char('.')], 96).await;
    assert!(
        changed.contains("again") && !changed.contains("[viewed]"),
        "{changed}"
    );
    let cleared = show(&store, &[Enter, Char('f'), mark], 96).await;
    assert!(cleared.contains("0 viewed"), "{cleared}");
    assert!(store.viewed(2).await.unwrap().is_empty());
    assert_eq!(store.viewed(1).await.unwrap().len(), 2);
}

#[tokio::test]
async fn viewed_folders_and_incomplete_trailing_files_do_not_inherit_marks() {
    let (_dir, store) = open().await;
    sample(&store).await;
    let tree = show(&store, &[Enter, Char('f'), Up, Char('V')], 90).await;
    assert!(tree.contains("Select a file"), "{tree}");
    show(&store, &[Enter, Tab, Char('.'), Char('V')], 90).await;
    review(&store, &format!("TRUNCATED: partial\n{PATCH}")).await;
    assert!(store.viewed(2).await.unwrap().is_empty());
}
