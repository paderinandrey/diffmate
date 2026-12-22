mod agent_run;
mod cancelled;
mod cleanup;
mod outcome;
mod process;
mod read_retry;
mod resolve;
mod result;
pub(crate) mod route;
mod run;
mod steps;
#[cfg(test)]
mod tests;

#[cfg(test)]
pub(crate) use agent_run::fakes::FakeGit;

use crate::agent::Agent;
use crate::cancel::{self, CancelRx};
use crate::config::Settings;
use crate::crash::crash_point;
use crate::gh::Gh;
use crate::git::Git;
use crate::paths::Paths;
use crate::pr_url::PrRef;
use crate::store::Store;
use crate::store::jobs::EnqueuedJob;
use cancelled::cancelled_before_run;
use result::job_failed;

pub(crate) use result::{Follow, JobEnd, ReviewResult};

pub(crate) struct Deps<G, H, A> {
    pub git: G,
    pub gh: H,
    pub agent: A,
    pub settings: Settings,
}

pub(crate) async fn execute_review_job<G: Git, H: Gh, A: Agent>(
    paths: &Paths,
    store: &Store,
    deps: &Deps<G, H, A>,
    pr: &PrRef,
    job: &EnqueuedJob,
    cancel: &CancelRx,
) -> ReviewResult {
    let mut stop = cancel.clone();
    let started = match store.start_job(job.job_id).await {
        Ok(Some(started)) => started,
        Ok(None) => return result::stored(store, job).await,
        Err(error) => {
            return ReviewResult::JobFailed {
                reason: error.to_string(),
            };
        }
    };
    crash_point!("job-started");
    let resolved = cancel::raced(
        &mut stop,
        resolve::resolve(paths, store, deps, pr, job, &started),
    )
    .await;
    match resolved {
        None => cancelled_before_run(store, job, &deps.settings).await,
        Some(Ok(None)) => result::stored(store, job).await,
        Some(Ok(Some((meta, revision)))) => {
            crash_point!("revision");
            let repo = paths.repo_dir(&pr.owner, &pr.repo);
            let selecting = route::select(
                &deps.settings.review,
                pr,
                &repo,
                &deps.git,
                &revision,
                (store, job.job_id),
                started.reviewer.as_deref(),
            );
            let choice = match cancel::raced(&mut stop, selecting).await {
                None => return cancelled_before_run(store, job, &deps.settings).await,
                Some(Err(error)) => return job_failed(store, job, error.to_string()).await,
                Some(Ok(choice)) => choice,
            };
            if !started.force {
                match store
                    .succeeded_run_for_head(
                        job.target_id,
                        &revision.head_sha,
                        &choice,
                        meta.merged().then_some(revision.merge_base_sha.as_str()),
                    )
                    .await
                {
                    Ok(Some(run)) => return result::reuse(store, job, run).await,
                    Ok(None) => {}
                    Err(error) => return job_failed(store, job, error.to_string()).await,
                }
            }
            let revisions = (&meta, &revision, &choice);
            run::review_run(paths, store, deps, (pr, job), revisions, cancel).await
        }
        Some(Err(error)) => {
            read_retry::handle(
                store,
                job,
                started.origin,
                deps.settings.max_retries(),
                error,
            )
            .await
        }
    }
}
