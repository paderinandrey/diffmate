use super::jobs::EnqueuedJob;
use super::records::{Metrics, Revision};
use super::retry::apply_job_next;
use super::{JobId, RunId, Store, now_ms};
use crate::agent::{FailureDetail, FailureKind};
use crate::cancel::StopReason;
use crate::error::Error;
use crate::recovery::rules::JobNext;
use crate::runner::route::Choice;
use rusqlite::{OptionalExtension, TransactionBehavior, params};

impl Store {
    pub async fn set_stop_reason_for_run(
        &self,
        run: RunId,
        reason: StopReason,
    ) -> Result<bool, Error> {
        self.call(move |conn| {
            let sql = "UPDATE jobs SET stop_reason = ?1, updated_at = ?2
                       WHERE id = (SELECT job_id FROM runs WHERE id = ?3)
                       AND stop_reason IS NULL";
            conn.execute(sql, params![reason.as_str(), now_ms(), run])
                .map(|changed| changed == 1)
        })
        .await
    }

    pub async fn previous_reviewer(
        &self,
        job: JobId,
        head: String,
    ) -> Result<Option<(String, String)>, Error> {
        self.call(move |conn| {
            conn.query_row(
                "SELECT reviewer, reviewer_model FROM runs
                WHERE job_id = ?1 AND head_sha = ?2 ORDER BY id DESC LIMIT 1",
                params![job, head],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
        })
        .await
    }

    #[cfg(test)]
    pub async fn insert_running_run(
        &self,
        job: &EnqueuedJob,
        revision: &Revision,
    ) -> Result<RunId, Error> {
        self.insert_review(
            job,
            revision,
            &Choice {
                codex_model: None,
                reason: "configured",
            },
        )
        .await
    }

    pub async fn insert_review(
        &self,
        job: &EnqueuedJob,
        revision: &Revision,
        choice: &Choice,
    ) -> Result<RunId, Error> {
        let (reviewer, model, reason) =
            (choice.provider(), choice.model().to_owned(), choice.reason);
        let (target, job_id) = (job.target_id, job.job_id);
        let (head, merge_base) = (revision.head_sha.clone(), revision.merge_base_sha.clone());
        let (tip, base_ref) = (revision.base_tip_sha.clone(), revision.base_ref.clone());
        self.call(move |conn| {
            let sql = "INSERT INTO runs (target_id, job_id, state, head_sha, merge_base_sha,
                       base_tip_sha, base_ref, created_at, reviewer, reviewer_model, reviewer_reason)
                       VALUES (?1, ?2, 'running', ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)";
            conn.execute(sql, params![target, job_id, head, merge_base, tip, base_ref, now_ms(), reviewer, model, reason])?;
            Ok(conn.last_insert_rowid())
        })
        .await
    }

    pub async fn finish_failed(
        &self,
        run: RunId,
        job: JobId,
        failure: (FailureKind, Option<StopReason>),
        detail: FailureDetail,
        metrics: Metrics,
        next: JobNext,
    ) -> Result<JobNext, Error> {
        let (kind, stop) = failure;
        let detail = serde_json::to_string(&detail)?;
        let cause = stop.filter(|reason| {
            matches!(kind, FailureKind::Interrupted)
                && matches!(reason, StopReason::Shutdown | StopReason::UserCancel)
        });
        self.call(move |conn| {
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let now = now_ms();
            tx.execute(
                "UPDATE runs SET state = 'failed', failure_kind = ?1, failure_detail = ?2,
                 total_cost_usd = ?3, duration_ms = ?4, finished_at = ?5, interrupted_cause = ?7
                 WHERE id = ?6",
                params![
                    kind.as_str(),
                    detail,
                    metrics.total_cost_usd,
                    metrics.duration_ms,
                    now,
                    run,
                    cause.map(StopReason::as_str)
                ],
            )?;
            let next = apply_job_next(&tx, job, next, now)?;
            tx.commit()?;
            Ok(next)
        })
        .await
    }

    pub async fn set_agent_process(
        &self,
        run: RunId,
        process: u32,
        group: u32,
    ) -> Result<(), Error> {
        self.call(move |conn| {
            let sql = "UPDATE runs SET agent_pid = ?1, agent_pgid = ?2 WHERE id = ?3";
            conn.execute(sql, params![process, group, run]).map(drop)
        })
        .await
    }
}
