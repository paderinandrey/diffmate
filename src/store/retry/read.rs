use super::{JobId, JobNext, JobOrigin, RetryState, Store, apply_job_next};
use crate::{
    error::Error,
    gh::transient::ReadFailure,
    recovery::rules::{Failure, after_failure},
    store::now_ms,
};
use rusqlite::{Connection, TransactionBehavior, params};

pub(super) fn state(conn: &Connection, job: JobId) -> rusqlite::Result<(JobOrigin, RetryState)> {
    conn.query_row(
        "SELECT origin,retry_count,max_retries FROM jobs WHERE id=?1",
        [job],
        |row| {
            Ok((
                JobOrigin::parse(&row.get::<_, String>(0)?)?,
                RetryState {
                    retry_count: row.get(1)?,
                    max_retries: row.get(2)?,
                },
            ))
        },
    )
}

impl Store {
    pub async fn resolve_read_failure(
        &self,
        job: JobId,
        failure: ReadFailure,
        max: u32,
    ) -> Result<Option<JobNext>, Error> {
        self.call(move |conn| {
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let active: bool = tx.query_row(
                "SELECT state='running' AND kind='review' AND origin='automatic'
                 FROM jobs WHERE id=?1",
                [job],
                |r| r.get(0),
            )?;
            if !active {
                return Ok(None);
            }
            let now = now_ms();
            if tx.execute(
                "UPDATE jobs SET state='cancelled', next_attempt_at=NULL, updated_at=?1
                 WHERE id=?2 AND state='running' AND failure_reason IS NOT NULL",
                params![now, job],
            )? != 0
            {
                tx.commit()?;
                return Ok(None);
            }
            let (origin, budget) = state(&tx, job)?;
            let next = after_failure(origin, &Failure::TransientRead(failure), budget, max, now);
            let next = apply_job_next(&tx, job, next, now)?;
            let changed = tx.execute(
                "UPDATE activity SET kind=?1,run_id=NULL
                 WHERE id=(SELECT max(id) FROM activity) AND job_id=?2 AND at=?3
                 AND kind IN ('retry','queued','failed')",
                params![failure.code, job, now],
            )?;
            if changed != 1 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            tx.commit()?;
            Ok(Some(next))
        })
        .await
    }
}
