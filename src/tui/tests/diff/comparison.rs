use super::{key, open, sample, show};
use crate::store::Store;
use crate::tui::tests::queue::{HEAD, count};
use ratatui::crossterm::event::KeyCode::{Char, Enter, Esc, Tab};

mod commits;

async fn next(store: &Store, previous: String, head: String) {
    store.call(move |db| {
        db.execute("UPDATE runs SET head_sha=?1 WHERE id=1", [&previous])?;
        db.execute("UPDATE targets SET head_sha=?1 WHERE id=1", [&head])?;
        db.execute_batch("UPDATE findings SET decision='kept' WHERE id='1';
            UPDATE findings SET decision='dropped' WHERE id='4';
            INSERT INTO jobs(id,kind,target_id,state,enqueued_by_pid,enqueued_by_started_at,created_at,updated_at)
            VALUES(2,'review',1,'succeeded',1,0,1,1)")?;
        db.execute("INSERT INTO runs(id,target_id,job_id,state,result,head_sha,merge_base_sha,base_tip_sha,base_ref,created_at)
            VALUES(2,1,2,'succeeded','findings',?1,'base','base','main',1)", [head])?;
        let output = serde_json::json!({"fixed_findings": [
            {"previous_finding_id":"1", "evidence":"Contradicted by link"},
            {"previous_finding_id":"2", "evidence":"Guard restored"},
            {"previous_finding_id":"4", "evidence":"Dropped, not fixed"},
            {"previous_finding_id":"unknown", "evidence":"Unrelated ID"}
        ]});
        db.execute("INSERT INTO drafts(id,run_id,original_output,created_at) VALUES(2,2,?1,1)", [output.to_string()])?;
        db.execute_batch("INSERT INTO findings(id,run_id,draft_id,ordinal,severity,path,title,body,previous_finding_id)
            VALUES('2.1',2,2,1,'high','src/a.rs','Amount is still wrong','Details','1'),
                  ('2.2',2,2,2,'low',NULL,'New risk','Details',NULL);")
    }).await.unwrap();
}

#[tokio::test]
async fn comparison_groups_only_explicit_fixes_and_keeps_decisions_and_publication_separate() {
    let (_tmp, store) = open().await;
    sample(&store).await;
    let before = show(&store, &[Enter, Char('C')], 100).await;
    assert!(before.contains("No earlier successful review"), "{before}");
    next(&store, "b".repeat(40), HEAD.into()).await;
    let keys = [Enter, Char('C'), Char('k'), Char('a'), Char('V'), Char('n')];
    let changes = show(&store, &keys, 110).await;
    for label in [
        "New (1)",
        "New risk",
        "Remaining (1)",
        "Amount is still wrong  hint: kept",
        "Fixed (agent assessment) (1)",
        "Guard restored",
        "Uncertain (2)",
        "Check tax",
        "Overview  [dropped]",
    ] {
        assert!(changes.contains(label), "missing {label}: {changes}");
    }
    assert_eq!(changes.matches("hint:").count(), 1, "{changes}");
    for absent in ["Contradicted by link", "Dropped, not fixed", "Unrelated ID"] {
        assert!(!changes.contains(absent), "{changes}");
    }
    let preview = show(&store, &[Enter, Char('C'), Esc, Char('p')], 110).await;
    assert!(
        preview.contains("2 undecided") && !preview.contains("Guard restored"),
        "{preview}"
    );
    assert_eq!(count(&store, "SELECT count(*) FROM publications").await, 0);
    assert_eq!(count(&store, "SELECT count(*) FROM jobs").await, 2);
}

#[tokio::test]
async fn comparison_cannot_infer_a_fix_on_the_same_commit() {
    let (_tmp, store) = open().await;
    sample(&store).await;
    next(&store, HEAD.into(), HEAD.into()).await;
    let text = show(&store, &[Enter, Char('C'), Tab, Tab], 100).await;
    assert!(
        text.contains("Uncertain (3)") && !text.contains("Guard restored"),
        "{text}"
    );
    assert!(text.contains("No earlier review of a different commit"));
}

#[tokio::test]
async fn a_replaced_draft_does_not_keep_search_hits_for_another_patch() {
    use crate::tui::model::Session;
    let (_tmp, store) = open().await;
    sample(&store).await;
    let mut session = Session::load(&store).await.unwrap();
    session.open_draft(&store).await.unwrap();
    for code in [Char('/'), Char('e'), Enter] {
        session.navigate(key(code)).unwrap();
    }
    next(&store, HEAD.into(), "c".repeat(40)).await;
    session.reload(&store).await.unwrap();
    assert!(!session.navigate(key(Char('n'))).unwrap());
}
