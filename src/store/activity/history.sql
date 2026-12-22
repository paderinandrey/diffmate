INSERT INTO activity(at,target_id,job_id,run_id,due,kind)
WITH recent AS (
    SELECT id, target_id, updated_at, state, held, next_attempt_at, retry_count, result_run_id
    FROM jobs
    WHERE kind = 'review'
    ORDER BY updated_at DESC, id DESC
    LIMIT ?1
), selected AS (
    SELECT j.*,
           coalesce(j.result_run_id, (SELECT max(id) FROM runs WHERE job_id = j.id)) AS run_id
    FROM recent j
)
SELECT j.updated_at, j.target_id, j.id, j.run_id, j.next_attempt_at,
       CASE
         WHEN j.state = 'succeeded' AND r.job_id <> j.id THEN 'reused'
         WHEN j.state = 'succeeded' THEN 'ready'
         WHEN j.state = 'queued' AND j.held = 1 THEN 'held'
         WHEN j.state = 'queued' AND j.retry_count > 0 THEN 'retry'
         WHEN j.state = 'running' AND r.state = 'running' THEN 'started'
         WHEN j.state = 'running' THEN 'preparing'
         ELSE j.state
       END
FROM selected j LEFT JOIN runs r ON r.id = j.run_id
ORDER BY j.updated_at, j.id
