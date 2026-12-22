use super::{Kind, open, process, seen};

#[tokio::test]
async fn reused_draft_discloses_empty_diff_without_exposing_findings() {
    let (_tmp, store) = open().await;
    store
        .apply_poll(vec![seen()], vec![], 1, 1, &process())
        .await
        .unwrap();
    store.call(|conn|conn.execute_batch(
        "UPDATE jobs SET state='running',updated_at=2;
         INSERT INTO runs(id,target_id,job_id,state,head_sha,base_tip_sha,merge_base_sha,base_ref,created_at,reviewer,reviewer_model,reviewer_reason)
           VALUES(1,1,1,'running','a','b','a','main',3,'codex','example','auto: Claude co-author');
         UPDATE runs SET state='succeeded',result='no_findings',finished_at=4;
         INSERT INTO drafts(id,run_id,original_output,review_patch,created_at) VALUES(1,1,'PRIVATE',X'',4);
         UPDATE jobs SET state='succeeded',result_run_id=1,updated_at=4;
         INSERT INTO jobs(id,kind,state,target_id,created_at,updated_at,enqueued_by_pid,enqueued_by_started_at) VALUES(2,'review','running',1,5,5,1,1);"
    )).await.unwrap();
    store.finish_reused(2, 1).await.unwrap();
    let view = store.activity().await.unwrap();
    assert_eq!(view.events[0].kind, Kind::Reused);
    assert_eq!(view.events[1].kind, Kind::Ready);
    assert_eq!(view.events[2].kind, Kind::Started);
    assert_eq!(view.events[0].detail, "0 findings, empty diff");
    assert_eq!(
        view.events[1].reviewer.as_deref(),
        Some("Codex (example) / auto: Claude co-author")
    );
    assert!(!format!("{view:?}").contains("PRIVATE"));
}

#[tokio::test]
async fn error_is_a_category_without_raw_agent_or_command_output() {
    let (_tmp, store) = open().await;
    store
        .apply_poll(vec![seen()], vec![], 1, 1, &process())
        .await
        .unwrap();
    store.call(|conn|conn.execute_batch(
        r#"UPDATE jobs SET state='running',updated_at=2;
        INSERT INTO runs(id,target_id,job_id,state,head_sha,base_tip_sha,merge_base_sha,base_ref,created_at)
          VALUES(1,1,1,'running','a','b','c','main',3);
        UPDATE runs SET state='failed',finished_at=4,failure_kind='agent_error',
          failure_detail='{"api_error_status":429,"message":"PRIVATE"}';
        UPDATE jobs SET state='failed',failure_reason='PRIVATE',updated_at=4;"#
    )).await.unwrap();
    let view = store.activity().await.unwrap();
    assert_eq!(view.events[0].kind, Kind::Failed);
    assert_eq!(view.events[0].detail, "Reviewer rate limit");
    assert!(!format!("{view:?}").contains("PRIVATE"));
}
