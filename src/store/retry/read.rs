use super::{JobId, JobNext, JobOrigin, RetryState, Store, apply_job_next};
use crate::{
    cancel::StopReason,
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

pub(crate) enum ReadOutcome {
    Finished,
    Stopped(JobNext),
    Lookup(JobNext),
}

impl Store {
    pub async fn resolve_read_failure(
        &self,
        job: JobId,
        failure: ReadFailure,
        max: u32,
    ) -> Result<ReadOutcome, Error> {
        self.call(move |conn| {
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let (active, stop): (bool, Option<String>) = tx.query_row(
                "SELECT state='running' AND kind='review' AND origin='automatic', stop_reason
                 FROM jobs WHERE id=?1",
                [job],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?;
            if !active {
                return Ok(ReadOutcome::Finished);
            }
            let now = now_ms();
            if tx.execute(
                "UPDATE jobs SET state='cancelled', next_attempt_at=NULL, updated_at=?1
                 WHERE id=?2 AND state='running' AND failure_reason IS NOT NULL",
                params![now, job],
            )? != 0
            {
                tx.commit()?;
                return Ok(ReadOutcome::Finished);
            }
            let (origin, budget) = state(&tx, job)?;
            let stop = stop.as_deref().and_then(StopReason::parse);
            let cause = if stop.is_some() {
                Failure::from_stop(stop)
            } else {
                Failure::TransientRead(failure)
            };
            let next = after_failure(origin, &cause, budget, max, now);
            let next = apply_job_next(&tx, job, next, now)?;
            if stop.is_some() {
                tx.commit()?;
                return Ok(ReadOutcome::Stopped(next));
            }
            let changed = tx.execute(
                "UPDATE activity SET kind=CASE WHEN due IS NULL THEN 'failed' ELSE 'retry' END,
                 read_failure=?1, run_id=NULL
                 WHERE id=(SELECT max(id) FROM activity) AND job_id=?2 AND at=?3
                 AND kind IN ('retry','queued','failed')",
                params![failure.code, job, now],
            )?;
            if changed != 1 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            tx.commit()?;
            Ok(ReadOutcome::Lookup(next))
        })
        .await
    }
}
