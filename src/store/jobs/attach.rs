use super::{EnqueueRequest, Enqueued, EnqueuedJob};
use crate::app::ProcessInfo;
use crate::error::Error;
use crate::pr_url::PrRef;
use crate::store::{Store, now_ms};
use rusqlite::{TransactionBehavior, params};

mod active;

impl Store {
    pub async fn enqueue_review(
        &self,
        pr: &PrRef,
        process: &ProcessInfo,
        request: EnqueueRequest,
    ) -> Result<Enqueued, Error> {
        self.enqueue_as(pr, process, request, None).await
    }

    pub async fn enqueue_as(
        &self,
        pr: &PrRef,
        process: &ProcessInfo,
        request: EnqueueRequest,
        reviewer: Option<crate::config::review::Mode>,
    ) -> Result<Enqueued, Error> {
        let reviewer = reviewer.map(crate::config::review::Mode::name);
        let (owner, repo, number) = (pr.owner.clone(), pr.repo.clone(), pr.number);
        let (pid, started) = (process.pid, process.started_at_ms);
        self.call(move |conn| {
            let number = i64::try_from(number)
                .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
            let now = now_ms();
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            tx.execute(
                "INSERT INTO targets (owner, repo, number, created_at) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT (owner, repo, number) DO NOTHING",
                params![owner, repo, number, now],
            )?;
            let target_id = tx.query_row(
                "SELECT id FROM targets WHERE owner = ?1 AND repo = ?2 AND number = ?3",
                params![owner, repo, number],
                |row| row.get(0),
            )?;
            if let Some(job_id) = active::find(&tx, target_id, request.force, now, reviewer)? {
                tx.commit()?;
                return Ok(Enqueued {
                    job: EnqueuedJob { target_id, job_id },
                    attached: true,
                });
            }
            tx.execute(
                "INSERT INTO jobs (kind, target_id, state, enqueued_by_pid,
                 enqueued_by_started_at, created_at, updated_at, origin, force, reviewer_override)
                 VALUES ('review', ?1, 'queued', ?2, ?3, ?4, ?4, ?5, ?6, ?7)",
                params![
                    target_id,
                    pid,
                    started,
                    now,
                    request.origin.as_str(),
                    request.force,
                    reviewer
                ],
            )?;
            let job_id = tx.last_insert_rowid();
            tx.commit()?;
            Ok(Enqueued {
                job: EnqueuedJob { target_id, job_id },
                attached: false,
            })
        })
        .await
    }
}
