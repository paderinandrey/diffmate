use super::signals::Signals;
use super::wait::{self, Waited};
use crate::app::AppConfig;
use crate::crash::crash_point;
use crate::error::Error;
use crate::git::Git;
use crate::pr_url::PrRef;
use crate::store::jobs::{EnqueueRequest, EnqueuedJob, JobProgress};
use crate::store::{Store, records::JobOrigin};
use crate::{recovery, render};

pub(super) async fn for_job<G: Git>(
    config: &AppConfig,
    store: &Store,
    git: &G,
    (pr, force, reviewer): (&PrRef, bool, Option<crate::config::review::Mode>),
    job: &mut EnqueuedJob,
    signals: &mut Signals,
) -> Result<Waited, Error> {
    loop {
        let waited = wait::until_lock_or_end(
            &config.paths.lock(),
            store,
            job.job_id,
            &pr.label(),
            signals,
        )
        .await?;
        let Waited::Locked(lock) = waited else {
            return Ok(waited);
        };
        lock.announce(crate::lock::Role::Review).await?;
        crash_point!("locked");
        let report = recovery::run(&config.paths, store, git, &config.settings).await?;
        crash_point!("recovered");
        for line in report.lines() {
            eprintln!("{}", render::sanitize(&line));
        }
        for notice in crate::notify::recovery::notices(store, &report.jobs).await? {
            if let Err(error) =
                crate::notify::deliver(&notice, config.settings.appearance.notification_emoji).await
            {
                eprintln!(
                    "notification-failed: {}",
                    render::sanitize(&error.to_string())
                );
            }
        }
        if report.manual_crashes.contains(&job.job_id) {
            let request = EnqueueRequest {
                origin: JobOrigin::Manual,
                force,
            };
            *job = store
                .enqueue_as(pr, &config.process, request, reviewer)
                .await?
                .job;
        }
        match store
            .job_progress(job.job_id, crate::store::now_ms())
            .await?
        {
            JobProgress::Finished => return Ok(Waited::Finished),
            JobProgress::Held => return Ok(Waited::Held),
            JobProgress::Active => return Ok(Waited::Locked(lock)),
            JobProgress::Delayed => {}
        }
    }
}
