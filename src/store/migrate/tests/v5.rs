use super::helpers::version;
use crate::error::Error;
use crate::paths::Paths;
use crate::store::Store;
use rusqlite::Connection;
use std::fs;
use tempfile::TempDir;

const DRAFT: &str = "INSERT INTO jobs (kind, target_id, state, enqueued_by_pid, enqueued_by_started_at, created_at, updated_at) VALUES ('review', 1, 'succeeded', 1, 1, 1, 1);
INSERT INTO runs (target_id, job_id, state, result, head_sha, merge_base_sha, base_tip_sha, base_ref, created_at) VALUES (1, 1, 'succeeded', 'findings', 'h', 'b', 'b', 'main', 1);
INSERT INTO drafts (run_id, original_output, created_at) VALUES (1, '{}', 1);";

const FINDINGS: &str = "INSERT INTO findings (id, run_id, draft_id, ordinal, severity, title, body) VALUES ('loose', 1, 1, 1, 'low', 'Loose', 'body');
INSERT INTO findings (id, run_id, draft_id, ordinal, severity, path, line, side, title, body) VALUES ('anchored', 1, 1, 2, 'high', 'src/a.rs', 3, 'RIGHT', 'Tight', 'body');";

fn version_four(extra: &str) -> (TempDir, Paths) {
    let tmp = TempDir::new().unwrap();
    let paths = Paths::new(tmp.path().join("state"), tmp.path().join("cache"));
    fs::create_dir_all(paths.state_dir()).unwrap();
    let conn = Connection::open(paths.db()).unwrap();
    for sql in [
        include_str!("../../schema.sql"),
        include_str!("../../migrate_v2.sql"),
        include_str!("../../migrate_v3.sql"),
        include_str!("../../migrate_v4.sql"),
        "INSERT INTO targets (owner, repo, number, tracking, created_at) VALUES ('o', 'r', 1, 'tracked', 1)",
    ] {
        conn.execute_batch(sql).unwrap();
    }
    if !extra.is_empty() {
        conn.execute_batch(extra).unwrap();
    }
    conn.pragma_update(None, "user_version", 4).unwrap();
    (tmp, paths)
}

fn backed_up(paths: &Paths, version: i64) -> bool {
    paths
        .state_dir()
        .join(format!("diffmate.db.v{version}-backup"))
        .exists()
}

#[tokio::test]
async fn version_four_is_snapshotted_then_upgraded() {
    let (_tmp, paths) = version_four(DRAFT);
    drop(Store::open(&paths).await.unwrap());
    let conn = Connection::open(paths.db()).unwrap();
    assert_eq!(version(&conn), crate::store::SCHEMA_VERSION);
    let included: i64 = conn
        .query_row("SELECT limitation_included FROM drafts", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(included, 0);
    let saved = paths.state_dir().join("diffmate.db.v4-backup");
    assert_eq!(version(&Connection::open(saved).unwrap()), 4);
    assert!(!backed_up(&paths, 3));
}

#[tokio::test]
async fn fresh_database_writes_no_backup() {
    let tmp = TempDir::new().unwrap();
    let paths = Paths::new(tmp.path().join("state"), tmp.path().join("cache"));
    drop(Store::open(&paths).await.unwrap());
    assert_eq!(
        version(&Connection::open(paths.db()).unwrap()),
        crate::store::SCHEMA_VERSION
    );
    assert!((1..=crate::store::SCHEMA_VERSION).all(|version| !backed_up(&paths, version)));
}

#[tokio::test]
async fn read_only_version_four_is_outdated_without_a_backup() {
    let (_tmp, paths) = version_four("");
    assert!(matches!(
        Store::open_read_only(&paths).await,
        Err(Error::SchemaOutdated(4))
    ));
    assert_eq!(version(&Connection::open(paths.db()).unwrap()), 4);
    assert!((1..=5).all(|version| !backed_up(&paths, version)));
}

#[tokio::test]
async fn null_line_findings_become_thread_status_none() {
    let (_tmp, paths) = version_four(&format!("{DRAFT}{FINDINGS}"));
    drop(Store::open(&paths).await.unwrap());
    let conn = Connection::open(paths.db()).unwrap();
    let status = |id: &str| -> String {
        conn.query_row(
            "SELECT thread_status FROM findings WHERE id = ?1",
            [id],
            |row| row.get(0),
        )
        .unwrap()
    };
    assert_eq!(status("loose"), "none");
    assert_eq!(status("anchored"), "unknown");
}

#[tokio::test]
async fn version_six_preserves_older_drafts_without_fabricating_a_patch() {
    let (_tmp, paths) = version_four(DRAFT);
    let conn = Connection::open(paths.db()).unwrap();
    conn.execute_batch(include_str!("../../migrate_v5.sql"))
        .unwrap();
    conn.execute_batch(include_str!("../../migrate_v6.sql"))
        .unwrap();
    conn.pragma_update(None, "user_version", 6).unwrap();
    drop(conn);
    let store = Store::open(&paths).await.unwrap();
    assert!(backed_up(&paths, 6));
    assert!(store.patch(1).await.unwrap().is_none());
    assert_eq!(store.displayed_draft(1).await.id, 1);
    assert_eq!(
        version(&Connection::open(paths.db()).unwrap()),
        crate::store::SCHEMA_VERSION
    );
}

async fn with_activity(version: i64) -> (TempDir, Paths) {
    tokio::task::spawn_blocking(move || {
        let (tmp, paths) = version_four(DRAFT);
        let conn = Connection::open(paths.db()).unwrap();
        for sql in [
            include_str!("../../migrate_v5.sql"),
            include_str!("../../migrate_v6.sql"),
            include_str!("../../migrate_v7.sql"),
            include_str!("../../migrate_v8.sql"),
            include_str!("../../migrate_v9.sql"),
            include_str!("../../migrate_v10.sql"),
        ] {
            conn.execute_batch(sql).unwrap();
        }
        conn.execute(include_str!("../../activity/history.sql"), [500])
            .unwrap();
        if version >= 11 {
            conn.execute_batch(include_str!("../../migrate_v11.sql"))
                .unwrap();
        }
        if version >= 12 {
            conn.execute_batch(include_str!("../../migrate_v12.sql"))
                .unwrap();
        }
        conn.pragma_update(None, "user_version", version).unwrap();
        (tmp, paths)
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn v12_upgrade_preserves_drafts_without_assuming_files_were_viewed() {
    let (_tmp, paths) = with_activity(12).await;
    let store = Store::open(&paths).await.unwrap();
    let draft = store.displayed_draft(1).await;
    assert_eq!(draft.id, 1);
    assert!(store.viewed(draft.id).await.unwrap().is_empty());
    assert!(backed_up(&paths, 12));
}

#[tokio::test]
async fn v11_upgrade_preserves_activity_without_fabricating_read_failures() {
    let (_tmp, paths) = with_activity(11).await;
    let store = Store::open(&paths).await.unwrap();
    let events = store.activity().await.unwrap().events;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].kind, crate::store::activity::Kind::Ready);
    let code: Option<String> = store
        .call(|conn| conn.query_row("SELECT read_failure FROM activity", [], |row| row.get(0)))
        .await
        .unwrap();
    assert_eq!(code, None);
    tokio::task::spawn_blocking(move || {
        let saved = paths.state_dir().join("diffmate.db.v11-backup");
        assert_eq!(version(&Connection::open(saved).unwrap()), 11);
        assert_eq!(
            version(&Connection::open(paths.db()).unwrap()),
            crate::store::SCHEMA_VERSION
        );
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn v10_upgrade_keeps_activity_and_does_not_infer_own_pr_permissions() {
    let (_tmp, paths) = with_activity(10).await;
    let store = Store::open(&paths).await.unwrap();
    assert_eq!(store.activity().await.unwrap().events.len(), 1);
    let rows: i64 = store
        .call(|conn| {
            conn.query_row(
                "SELECT count(*) FROM targets WHERE own_author IS NULL",
                [],
                |row| row.get(0),
            )
        })
        .await
        .unwrap();
    assert_eq!(rows, 1);
    tokio::task::spawn_blocking(move || assert!(backed_up(&paths, 10)))
        .await
        .unwrap();
}

#[tokio::test]
async fn v9_activity_log_seeds_one_record_per_job_without_fabricating_poll_health() {
    let (_tmp, paths) = tokio::task::spawn_blocking(|| {
        let (tmp, paths) = version_four(&format!("{DRAFT}{FINDINGS}"));
        let conn = Connection::open(paths.db()).unwrap();
        for sql in [
            include_str!("../../migrate_v5.sql"),
            include_str!("../../migrate_v6.sql"),
            include_str!("../../migrate_v7.sql"),
            include_str!("../../migrate_v8.sql"),
            include_str!("../../migrate_v9.sql"),
        ] {
            conn.execute_batch(sql).unwrap();
        }
        conn.pragma_update(None, "user_version", 9).unwrap();
        (tmp, paths)
    })
    .await
    .unwrap();
    for _ in 0..2 {
        let store = Store::open(&paths).await.unwrap();
        let log = store.activity().await.unwrap();
        assert_eq!(log.events.len(), 1);
        assert!(log.success.is_none() && log.error.is_none());
        assert_eq!(log.events[0].kind, crate::store::activity::Kind::Ready);
        assert_eq!(log.events[0].detail, "2 findings");
    }
    tokio::task::spawn_blocking(move || assert!(backed_up(&paths, 9)))
        .await
        .unwrap();
}

#[tokio::test]
async fn v8_upgrade_preserves_drafts_and_identifies_historical_grok_runs() {
    let (_tmp, paths) = tokio::task::spawn_blocking(|| {
        let (tmp, paths) = version_four(DRAFT);
        let conn = Connection::open(paths.db()).unwrap();
        for sql in [
            include_str!("../../migrate_v5.sql"),
            include_str!("../../migrate_v6.sql"),
            include_str!("../../migrate_v7.sql"),
            include_str!("../../migrate_v8.sql"),
        ] {
            conn.execute_batch(sql).unwrap();
        }
        conn.pragma_update(None, "user_version", 8).unwrap();
        (tmp, paths)
    })
    .await
    .unwrap();
    let store = Store::open(&paths).await.unwrap();
    assert_eq!(store.displayed_draft(1).await.id, 1);
    tokio::task::spawn_blocking(move || {
        assert!(backed_up(&paths,8));
        let conn=Connection::open(paths.db()).unwrap();
        let correct: bool=conn.query_row("SELECT reviewer='grok' AND reviewer_model='cli-default' AND reviewer_reason='legacy' FROM runs WHERE id=1",[],|row|row.get(0)).unwrap();
        assert!(correct);
    }).await.unwrap();
}

#[tokio::test]
async fn version_seven_is_backed_up_before_creating_the_thread_queue() {
    let (_tmp, paths) = tokio::task::spawn_blocking(|| {
        let (tmp, paths) = version_four(DRAFT);
        let conn = Connection::open(paths.db()).unwrap();
        for sql in [
            include_str!("../../migrate_v5.sql"),
            include_str!("../../migrate_v6.sql"),
            include_str!("../../migrate_v7.sql"),
        ] {
            conn.execute_batch(sql).unwrap();
        }
        conn.pragma_update(None, "user_version", 7).unwrap();
        (tmp, paths)
    })
    .await
    .unwrap();
    let store = Store::open(&paths).await.unwrap();
    tokio::task::spawn_blocking(move || assert!(backed_up(&paths, 7)))
        .await
        .unwrap();
    assert!(!store.thread_work().await.unwrap());
    assert_eq!(store.displayed_draft(1).await.id, 1);
}

#[tokio::test]
async fn version_five_upgrade_does_not_assume_that_untracked_means_closed() {
    let (_tmp, paths) = version_four(DRAFT);
    let conn = Connection::open(paths.db()).unwrap();
    conn.execute_batch(include_str!("../../migrate_v5.sql"))
        .unwrap();
    conn.execute("UPDATE targets SET tracking = 'untracked'", [])
        .unwrap();
    conn.pragma_update(None, "user_version", 5).unwrap();
    assert!(matches!(
        Store::open_read_only(&paths).await,
        Err(Error::SchemaOutdated(5))
    ));
    let store = Store::open(&paths).await.unwrap();
    assert_eq!(version(&conn), crate::store::SCHEMA_VERSION);
    assert!(backed_up(&paths, 5));
    assert_eq!(store.pending_ref_cleanup().await.unwrap(), []);
}

#[tokio::test]
async fn an_upgrade_retires_legacy_automatic_retries_on_discarded_targets() {
    let (_tmp, paths) = version_four("");
    let conn = Connection::open(paths.db()).unwrap();
    conn.execute_batch(include_str!("../../migrate_v5.sql"))
        .unwrap();
    conn.execute_batch(
        "UPDATE targets SET tracking = 'untracked', queued_head = 'abc';
         INSERT INTO jobs (origin, kind, state, target_id, enqueued_by_pid, enqueued_by_started_at,
                           created_at, updated_at, retry_count, max_retries, next_attempt_at)
         VALUES ('automatic', 'review', 'queued', 1, 1, 1, 1, 1, 1, 2, 20),
                ('manual', 'review', 'queued', 1, 1, 1, 1, 1, 0, NULL, NULL);",
    )
    .unwrap();
    conn.pragma_update(None, "user_version", 5).unwrap();
    let store = Store::open(&paths).await.unwrap();
    assert_eq!(store.stored_result(1).await.unwrap().state, "cancelled");
    let (_, retry) = store.job_retry_state(1).await.unwrap();
    assert_eq!((retry.retry_count, retry.max_retries), (1, Some(2)));
    assert_eq!(
        store
            .next_runnable_job(100)
            .await
            .unwrap()
            .unwrap()
            .job
            .job_id,
        2
    );
}
