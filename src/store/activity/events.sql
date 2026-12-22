SELECT a.id, a.at, a.kind, a.read_failure, a.due, j.origin,
       t.owner || '/' || t.repo || '#' || t.number AS label,
       r.reviewer, r.reviewer_model, r.reviewer_reason, r.failure_kind, r.interrupted_cause,
       length(d.review_patch) = 0 AS empty_diff,
       CASE
         WHEN a.kind NOT IN ('retry','failed') THEN NULL
         WHEN r.id IS NULL AND j.failure_reason LIKE 'Codex requires%' THEN 'policy'
         WHEN r.id IS NULL AND j.failure_reason LIKE 'gh %' THEN 'github'
         WHEN r.id IS NULL AND j.failure_reason LIKE 'git %' THEN 'git'
         WHEN json_valid(r.failure_detail) THEN
           CASE
             WHEN json_extract(r.failure_detail,'$.api_error_status') = 429 THEN 'rate_limit'
             WHEN json_extract(r.failure_detail,'$.api_error_status') IN (401,403) THEN 'auth'
             WHEN json_extract(r.failure_detail,'$.api_error_status') BETWEEN 500 AND 599 THEN 'server'
             WHEN json_extract(r.failure_detail,'$.message') = 'Grok CLI is not authenticated' THEN 'auth'
             WHEN json_extract(r.failure_detail,'$.errors[0]') LIKE 'outputSchema (--json-schema) does not apply to Cursor-managed inference%' THEN 'schema'
           END
       END AS problem,
       CASE WHEN a.kind IN ('ready', 'reused')
            THEN (SELECT count(*) FROM findings WHERE run_id = a.run_id)
            ELSE 0 END AS findings
FROM activity a
JOIN targets t ON t.id = a.target_id
LEFT JOIN jobs j ON j.id = a.job_id
LEFT JOIN runs r ON r.id = a.run_id
LEFT JOIN drafts d ON d.run_id = a.run_id
ORDER BY a.id DESC
