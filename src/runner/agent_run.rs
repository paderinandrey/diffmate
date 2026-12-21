use super::Deps;
use super::process::record_agent_process;
use super::steps::{Prepared, prepare};
use crate::agent::{Agent, AgentOutcome, FailureDetail, FailureKind};
use crate::cancel::{self, CancelRx};
use crate::crash::crash_point;
use crate::gh::{Gh, PrMeta};
use crate::git::Git;
use crate::paths::Paths;
use crate::pr_url::PrRef;
use crate::store::records::{Metrics, Revision};
use crate::store::{RunId, Store, TargetId};
use tokio::sync::mpsc;

mod deadline;
#[cfg(test)]
pub(super) mod fakes;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod timing_tests;

pub(super) async fn run_agent<G: Git, H: Gh, A: Agent>(
    paths: &Paths,
    store: &Store,
    deps: &Deps<G, H, A>,
    ids: (&PrRef, TargetId, RunId),
    revisions: (&PrMeta, &Revision, &super::route::Choice),
    cancel: &CancelRx,
) -> (AgentOutcome, Prepared) {
    let mut warning = None;
    let persist = async { warning = deadline::persist_timeout(store, ids.2).await };
    let (outcome, mut prepared) = deadline::with_deadline(
        cancel,
        deps.settings.run_timeout(),
        || persist,
        |cancel| async move { execute(paths, store, deps, ids, revisions, &cancel).await },
    )
    .await;
    prepared.warnings.extend(warning);
    (outcome, prepared)
}

async fn execute<G: Git, H: Gh, A: Agent>(
    paths: &Paths,
    store: &Store,
    deps: &Deps<G, H, A>,
    ids: (&PrRef, TargetId, RunId),
    revisions: (&PrMeta, &Revision, &super::route::Choice),
    cancel: &CancelRx,
) -> (AgentOutcome, Prepared) {
    let run = ids.2;
    let mut stop = cancel.clone();
    let preparing = prepare(paths, store, deps, ids, (revisions.0, revisions.1));
    let (request, mut prepared) = match cancel::raced(&mut stop, preparing).await {
        None => {
            let cancelled = AgentOutcome::Cancelled {
                metrics: Metrics::default(),
            };
            return (cancelled, Prepared::default());
        }
        Some(Ok(ready)) => ready,
        Some(Err(error)) => {
            let detail = FailureDetail {
                message: format!("prepare: {error}"),
                ..FailureDetail::default()
            };
            let kind = FailureKind::CliError;
            let metrics = Metrics::default();
            return (
                AgentOutcome::Failed {
                    kind,
                    detail,
                    metrics,
                },
                Prepared::default(),
            );
        }
    };
    let (hook, pids) = mpsc::unbounded_channel();
    let mut request = request;
    request.codex_model.clone_from(&revisions.2.codex_model);
    let request = request
        .with_guard(paths.state_dir().to_path_buf())
        .with_cancel(cancel.clone())
        .with_spawn_hook(hook);
    let running = async {
        crash_point!("agent-start");
        let outcome = deps.agent.run(&request).await;
        drop(request);
        outcome
    };
    let (outcome, problems) = tokio::join!(running, record_agent_process(store, run, pids));
    prepared.warnings.extend(problems);
    (outcome, prepared)
}
