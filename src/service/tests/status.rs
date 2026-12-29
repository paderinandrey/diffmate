use super::{DEFAULT, DISABLED, Fake, IDLE, RUNNING, execute, fixture, invoke, unloaded};
use super::{Error, Failure, Operation, RefCell, ServiceCommand};
use crate::store::Store;

#[tokio::test]
async fn status_reads_last_success_and_all_running_jobs_even_with_broken_config() {
    let (_dir, config, _) = fixture();
    std::fs::write(&config.config_file, "[bad").unwrap();
    let store = Store::open(&config.paths).await.unwrap();
    store
        .call(|db| {
            db.execute_batch(
                "UPDATE poll_health SET success_at=60000,requests=0,error_at=120000,error='failed';
                 INSERT INTO targets(id,owner,repo,number,created_at) VALUES(1,'org','repo',7,0);
                 INSERT INTO jobs(id,kind,state,target_id,created_at,updated_at,enqueued_by_pid,enqueued_by_started_at)
                 VALUES (1,'review','running',1,0,0,1,0), (2,'sync','running',1,0,0,1,0),
                        (3,'publish','queued',1,0,0,1,0);",
            )
        })
        .await
        .unwrap();
    let text = invoke(
        &config,
        ServiceCommand::Status,
        [
            (Operation::Print, Ok(RUNNING)),
            (Operation::PrintDisabled, Ok(DISABLED)),
        ],
    )
    .await
    .unwrap();
    assert!(text.contains("loaded, running (PID 456)"));
    assert!(text.contains("autostart: disabled"));
    assert!(
        text.contains("last successful GitHub poll: 1970-01-01T00:01:00Z (direct requests: 0)")
    );
    assert!(text.ends_with("running jobs: #1 review org/repo#7, #2 sync org/repo#7"));
    assert!(!text.contains("publish"));
}

#[tokio::test]
async fn incompatible_database_does_not_hide_launchd_status_or_trigger_a_migration() {
    let (_dir, config, _) = fixture();
    let store = Store::open(&config.paths).await.unwrap();
    let old = crate::store::SCHEMA_VERSION - 1;
    store
        .call(move |db| db.pragma_update(None, "user_version", old))
        .await
        .unwrap();
    let cli = Fake(RefCell::new(
        [
            (Operation::Print, Ok(IDLE)),
            (Operation::PrintDisabled, Ok(DEFAULT)),
        ]
        .into(),
    ));
    let results = execute(&config, ServiceCommand::Status, &cli).await;
    assert!(
        results[0]
            .as_ref()
            .unwrap()
            .ends_with(": loaded, not running")
    );
    assert_eq!(results[1].as_ref().unwrap(), "autostart: enabled");
    assert!(
        matches!(&results[2], Err(Failure::App(Error::SchemaOutdated(version))) if *version == old)
    );
    let version: i64 = store
        .call(|db| db.pragma_query_value(None, "user_version", |row| row.get(0)))
        .await
        .unwrap();
    assert_eq!(version, old);
}

#[tokio::test]
async fn missing_plist_explains_install_without_creating_state_or_enabling() {
    let (_dir, config, plist) = fixture();
    std::fs::remove_file(plist).unwrap();
    let text = invoke(&config, ServiceCommand::Status, [unloaded()])
        .await
        .unwrap();
    assert!(text.contains("not loaded, not running"));
    assert!(text.contains("autostart: disabled (missing plist"));
    assert!(text.contains("docs/install.md"));
    assert!(text.contains("last successful GitHub poll: none recorded"));
    assert!(text.contains("running jobs: none"));
    let start = invoke(&config, ServiceCommand::Start, [unloaded()]).await;
    let enable = invoke(&config, ServiceCommand::Enable, []).await;
    for result in [start, enable] {
        assert!(result.unwrap_err().to_string().contains("docs/install.md"));
    }
    assert!(!config.paths.state_dir().exists());
}
