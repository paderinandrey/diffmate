use super::records::JobOrigin;
use super::{JobId, Store, TargetId, now_ms};
use crate::cancel::StopReason;
use crate::error::Error;
use rusqlite::{OptionalExtension, params};

mod attach;
#[cfg(test)]
mod tests;

pub(crate) struct EnqueuedJob {
    pub target_id: TargetId,
    pub job_id: JobId,
}

pub(crate) struct EnqueueRequest {
    pub origin: JobOrigin,
    pub force: bool,
}

pub(crate) struct Enqueued {
    pub job: EnqueuedJob,
    pub attached: bool,
}

pub(crate) struct StartedJob {
    pub own_author: Option<String>,
    pub reviewer: Option<String>,
    pub force: bool,
    pub origin: JobOrigin,
    pub head_sha: Option<String>,
}

pub(crate) enum JobProgress {
    Active,
    Delayed,
    Held,
    Finished,
}

impl Store {
    pub async fn job_progress(&self, job: JobId, now: i64) -> Result<JobProgress, Error> {
        self.call(move |conn| {
            conn.query_row(
                "SELECT state, held, next_attempt_at FROM jobs WHERE id = ?1",
                [job],
                |row| {
                    let state: String = row.get(0)?;
                    Ok(match state.as_str() {
                        "queued" if row.get::<_, bool>(1)? => JobProgress::Held,
                        "queued" if row.get::<_, Option<i64>>(2)?.is_some_and(|due| due > now) => {
                            JobProgress::Delayed
                        }
                        "queued" | "running" | "needs_confirmation" => JobProgress::Active,
                        _ => JobProgress::Finished,
                    })
                },
            )
        })
        .await
    }

    pub async fn set_stop_reason(&self, job: JobId, reason: StopReason) -> Result<bool, Error> {
        self.call(move |conn| {
            let sql = "UPDATE jobs SET stop_reason = ?1, updated_at = ?2
                       WHERE id = ?3 AND stop_reason IS NULL AND state = 'running'";
            conn.execute(sql, params![reason.as_str(), now_ms(), job])
                .map(|changed| changed == 1)
        })
        .await
    }

    pub async fn stop_reason(&self, job: JobId) -> Result<Option<StopReason>, Error> {
        self.call(move |conn| {
            let sql = "SELECT stop_reason FROM jobs WHERE id = ?1";
            let reason: Option<String> = conn.query_row(sql, [job], |row| row.get(0))?;
            Ok(reason.as_deref().and_then(StopReason::parse))
        })
        .await
    }

    pub async fn start_job(&self, job: JobId) -> Result<Option<StartedJob>, Error> {
        self.call(move |conn| {
            let sql = "UPDATE jobs SET state = 'running', updated_at = ?1
                       WHERE id = ?2 AND state = 'queued' RETURNING force, origin, head_sha, reviewer_override,
                       (SELECT own_author FROM targets WHERE targets.id=jobs.target_id)";
            conn.query_row(sql, params![now_ms(), job], |row| {
                Ok(StartedJob {
                    force: row.get(0)?,
                    origin: JobOrigin::parse(row.get_ref(1)?.as_str()?)?,
                    head_sha: row.get(2)?,
                    reviewer: row.get(3)?,
                    own_author: row.get(4)?,
                })
            })
            .optional()
        })
        .await
    }

    pub async fn job_label(&self, job: JobId) -> Result<String, Error> {
        self.call(move |conn| {
            let sql = "SELECT t.owner, t.repo, t.number FROM jobs j
                       JOIN targets t ON t.id = j.target_id WHERE j.id = ?1";
            conn.query_row(sql, [job], |row| {
                let number: i64 = row.get(2)?;
                let number = u64::try_from(number).map_err(|error| {
                    rusqlite::Error::FromSqlConversionFailure(
                        2,
                        rusqlite::types::Type::Integer,
                        Box::new(error),
                    )
                })?;
                Ok(crate::pr_url::PrRef {
                    owner: row.get(0)?,
                    repo: row.get(1)?,
                    number,
                }
                .label())
            })
        })
        .await
    }

    pub async fn job_failure_reason(&self, job: JobId) -> Result<Option<String>, Error> {
        self.call(move |conn| {
            let sql = "SELECT failure_reason FROM jobs WHERE id = ?1";
            conn.query_row(sql, [job], |row| row.get(0))
        })
        .await
    }

    pub async fn fail_job(&self, job: JobId, reason: String) -> Result<(), Error> {
        self.call(move |conn| {
            let sql = "UPDATE jobs SET state = 'failed', failure_reason = ?1, updated_at = ?2
                       WHERE id = ?3";
            conn.execute(sql, params![reason, now_ms(), job]).map(drop)
        })
        .await
    }
}
