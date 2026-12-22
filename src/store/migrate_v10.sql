CREATE TABLE poll_health (
    id INTEGER PRIMARY KEY CHECK(id = 1),
    success_at INTEGER,
    requests INTEGER NOT NULL DEFAULT 0,
    error_at INTEGER,
    error TEXT
);
INSERT INTO poll_health (id) VALUES (1);

CREATE TABLE activity (
    id INTEGER PRIMARY KEY,
    at INTEGER NOT NULL,
    target_id INTEGER NOT NULL REFERENCES targets(id) ON DELETE CASCADE,
    job_id INTEGER REFERENCES jobs(id) ON DELETE CASCADE,
    run_id INTEGER REFERENCES runs(id) ON DELETE CASCADE,
    due INTEGER,
    kind TEXT NOT NULL
);
CREATE INDEX runs_job_activity ON runs(job_id);
CREATE INDEX findings_run_activity ON findings(run_id);

CREATE TRIGGER review_queued AFTER INSERT ON jobs
WHEN NEW.kind = 'review' AND NEW.state = 'queued'
BEGIN
    INSERT INTO activity(at, target_id, job_id, due, kind)
    VALUES(NEW.created_at, NEW.target_id, NEW.id, NEW.next_attempt_at,
           CASE WHEN NEW.held = 1 THEN 'held' ELSE 'queued' END);
END;

CREATE TRIGGER review_started AFTER INSERT ON runs
WHEN NEW.state = 'running'
BEGIN
    INSERT INTO activity(at, target_id, job_id, run_id, kind)
    VALUES(NEW.created_at, NEW.target_id, NEW.job_id, NEW.id, 'started');
END;

CREATE TRIGGER review_changed AFTER UPDATE OF state, held, next_attempt_at, head_sha ON jobs
WHEN NEW.kind = 'review' AND (
    NEW.state <> OLD.state OR
    (NEW.state = 'queued' AND (
        NEW.held <> OLD.held OR
        NEW.head_sha IS NOT OLD.head_sha OR
        NEW.next_attempt_at IS NOT OLD.next_attempt_at
    ))
)
BEGIN
    INSERT INTO activity(at, target_id, job_id, run_id, due, kind)
    SELECT NEW.updated_at, NEW.target_id, NEW.id, r.id,
           CASE WHEN NEW.state = 'queued' THEN NEW.next_attempt_at END,
           CASE
             WHEN NEW.state = 'succeeded' AND r.job_id <> NEW.id THEN 'reused'
             WHEN NEW.state = 'succeeded' THEN 'ready'
             WHEN NEW.state = 'running' THEN 'preparing'
             WHEN NEW.state = 'queued' AND NEW.held = 1 THEN 'held'
             WHEN NEW.state = 'queued' AND r.state = 'failed' THEN 'retry'
             ELSE NEW.state
           END
    FROM (SELECT 1) LEFT JOIN runs r ON r.id = CASE
      WHEN NEW.state = 'succeeded' THEN NEW.result_run_id
      WHEN NEW.state IN ('queued','failed') AND OLD.state = 'running'
      THEN (SELECT max(id) FROM runs WHERE job_id = NEW.id AND finished_at = NEW.updated_at)
    END;
END;

CREATE TRIGGER trim_activity AFTER INSERT ON activity
BEGIN
    DELETE FROM activity WHERE id <= NEW.id - 500;
END;
