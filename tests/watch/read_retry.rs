use super::{
    BufReader, Sandbox, Signal, URL, count, database, debug_enqueue, kill_process, process,
    read_until, spawn_watch,
};

#[test]
fn automatic_lookup_503_schedules_retry_and_reports_it_without_model_or_publication() {
    let s = Sandbox::new();
    s.gh.route("search prs", "[]");
    s.gh.route_fail("pr view", "HTTP 503, PRIVATE diagnostic", 1);
    assert!(debug_enqueue(&s, URL, &["--automatic"]).status.success());
    let mut watch = spawn_watch(&s);
    let mut lines = BufReader::new(watch.stderr.take().unwrap());
    read_until(&mut lines, "job 1 review o/r#1 started");
    let next = read_until(&mut lines, "job 1 review o/r#1");
    kill_process(process::pid(watch.id()), Signal::TERM).unwrap();
    assert!(watch.wait().unwrap().success());
    assert!(
        next.contains("gh pr view") && next.contains("retry 1 of 2 at "),
        "{next}"
    );
    assert!(!next.contains("PRIVATE"));
    let db = database(&s);
    assert_eq!(
        count(
            &db,
            "SELECT count(*) FROM jobs WHERE state='queued' AND retry_count=1 AND max_retries=2 AND next_attempt_at=updated_at+60000"
        ),
        1
    );
    assert_eq!(count(&db, "SELECT count(*) FROM runs"), 0);
    assert_eq!(count(&db, "SELECT count(*) FROM publications"), 0);
    assert!(s.claude.calls().is_empty());
    let status = s.run(&["status"]);
    let text = String::from_utf8_lossy(&status.stdout);
    assert!(text.contains("retry 1 of 2"), "{text}");
}

#[test]
fn manual_lookup_503_does_not_schedule_a_background_retry() {
    let s = Sandbox::new();
    s.gh.route_fail("pr view", "HTTP 503", 1);
    let result = s.run(&["review", URL]);
    assert!(!result.status.success());
    let db = database(&s);
    assert_eq!(
        count(
            &db,
            "SELECT count(*) FROM jobs WHERE state='failed' AND retry_count=0 AND next_attempt_at IS NULL"
        ),
        1
    );
    assert!(s.claude.calls().is_empty());
}
