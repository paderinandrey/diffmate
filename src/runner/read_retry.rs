use super::{JobEnd, ReviewResult, job_failed, result};
use crate::error::Error;
use crate::gh::transient::ReadFailure;
use crate::recovery::rules::JobNext;
use crate::store::{Store, jobs::EnqueuedJob, records::JobOrigin, retry::ReadOutcome};

pub(super) async fn handle(
    store: &Store,
    job: &EnqueuedJob,
    origin: JobOrigin,
    max: u32,
    error: Error,
) -> ReviewResult {
    let Some(failure) = ReadFailure::classify(&error).filter(|_| origin == JobOrigin::Automatic)
    else {
        return job_failed(store, job, error.to_string()).await;
    };
    match store.resolve_read_failure(job.job_id, failure, max).await {
        Ok(ReadOutcome::Stopped(next)) => ReviewResult::Cancelled {
            run_id: None,
            job_end: JobEnd::from(&next),
        },
        Ok(ReadOutcome::Lookup(JobNext::Requeue {
            retry_count,
            max_retries: Some(limit),
            next_attempt_at: Some(at),
        })) => {
            let message = format!(
                "{}, retry {retry_count} of {limit} at {}",
                failure.message,
                crate::watch::utc(at)
            );
            ReviewResult::ReadRetry { message }
        }
        Ok(ReadOutcome::Lookup(JobNext::Fail { reason, .. })) => ReviewResult::JobFailed { reason },
        Ok(_) => result::stored(store, job).await,
        Err(e) => {
            job_failed(
                store,
                job,
                format!("{}; recording retry failed: {e}", failure.message),
            )
            .await
        }
    }
}
