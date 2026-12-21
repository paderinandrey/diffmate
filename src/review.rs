use crate::agent::ReviewCli;
use crate::app::AppConfig;
use crate::cancel::StopReason;
use crate::config::review::Mode;
use crate::crash::crash_point;
use crate::error::Error;
use crate::gh::GhCli;
use crate::git::GitCli;
use crate::notify;
use crate::pr_url::{self, PrRef};
use crate::render;
use crate::runner::{self, Deps, ReviewResult};
use crate::store::{JobId, Store};
use std::process::ExitCode;
use tokio::sync::watch;

mod acquire;
mod follow;
mod print;
pub(crate) mod signals;
mod wait;

pub(crate) async fn run(
    config: &AppConfig,
    url: &str,
    force: bool,
    reviewer: Option<Mode>,
) -> ExitCode {
    let Ok(pr) = pr_url::parse(url) else {
        eprintln!(
            "error: not a github.com pull request URL: {}",
            render::sanitize(url)
        );
        return ExitCode::from(2);
    };
    match Box::pin(execute(config, &pr, force, reviewer)).await {
        Ok(code) => code,
        Err(error) => {
            eprintln!("error: {}", render::sanitize(&error.to_string()));
            ExitCode::FAILURE
        }
    }
}

async fn execute(
    config: &AppConfig,
    pr: &PrRef,
    force: bool,
    reviewer: Option<Mode>,
) -> Result<ExitCode, Error> {
    let deps = Deps {
        git: GitCli::new(&config.env),
        gh: GhCli::new(&config.env),
        agent: ReviewCli::new(config)?,
        settings: config.settings.clone(),
    };
    let store = Store::open(&config.paths).await?;
    let request = crate::store::jobs::EnqueueRequest {
        origin: crate::store::records::JobOrigin::Manual,
        force,
    };
    let enqueued = store
        .enqueue_as(pr, &config.process, request, reviewer)
        .await?;
    crash_point!("enqueued");
    let mut job = enqueued.job;
    if enqueued.attached {
        eprintln!("attached to job {}", job.job_id);
    }
    let mut signals = signals::Signals::new()?;
    let paths = &config.paths;
    loop {
        let waited = acquire::for_job(
            config,
            &store,
            &deps.git,
            (pr, force, reviewer),
            &mut job,
            &mut signals,
        )
        .await?;
        let lock = match waited {
            wait::Waited::Locked(lock) => lock,
            wait::Waited::Finished => return print::stored(&store, job.job_id, pr).await,
            wait::Waited::Held => {
                eprintln!(
                    "{}: automatic review held because the PR is a draft; run review again for a manual review",
                    render::sanitize(&pr.label())
                );
                return Ok(ExitCode::FAILURE);
            }
            wait::Waited::Stopped => return Ok(ExitCode::FAILURE),
        };
        let (stop, cancel) = watch::channel(false);
        let job_run = runner::execute_review_job(paths, &store, &deps, pr, &job, &cancel);
        let result = signals::until_done(
            stop,
            job_run,
            &store,
            job.job_id,
            StopReason::UserCancel,
            &mut signals,
        )
        .await?;
        for warning in crate::recovery::clean_closed_refs(paths, &store, &deps.git).await? {
            eprintln!("warning: {}", render::sanitize(&warning));
        }
        let code = print::result(&store, pr, &result).await?;
        notify_result(
            &store,
            job.job_id,
            pr,
            &result,
            config.settings.appearance.notification_emoji,
        )
        .await?;
        if follow::again(&result, *cancel.borrow()) {
            drop(lock);
            continue;
        }
        drop(lock);
        return Ok(code);
    }
}

async fn notify_result(
    store: &Store,
    job: JobId,
    pr: &PrRef,
    result: &ReviewResult,
    emoji: bool,
) -> Result<(), Error> {
    let (origin, _) = store.job_retry_state(job).await?;
    let Some(notice) = notify::for_result(store, job, origin, result, &pr.label()).await? else {
        return Ok(());
    };
    if let Err(error) = notify::deliver(&notice, emoji).await {
        eprintln!(
            "notification-failed: {}",
            render::sanitize(&error.to_string())
        );
    }
    Ok(())
}
