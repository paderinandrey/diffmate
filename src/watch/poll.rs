mod own;
mod schedule;
pub(super) use schedule::Schedule;

use crate::app::ProcessInfo;
use crate::error::Error;
use crate::gh::{DirectRequest, Gh, PrMeta};
use crate::pr_url::PrRef;
use crate::store::poll::{Absent, KnownTarget, Observation, ScanCoverage, SeenRequest};
use crate::store::{Store, now_ms};

pub(super) async fn once<H: Gh>(
    gh: &H,
    store: &Store,
    settings: &crate::config::Settings,
    process: &ProcessInfo,
) -> Result<(), Error> {
    let direct = crate::gh::read_with_timeout("search prs", gh.search_review_requested()).await?;
    let known = store.poll_targets().await?;
    let (mut seen, mut absent) = present(gh, &known, &direct.hits).await;
    let authored = Box::pin(own::append(
        gh,
        &settings.review,
        &known,
        &direct.hits,
        &mut seen,
        &mut absent,
    ))
    .await;
    absent.extend(missing(gh, &known, &direct.hits, &seen).await);
    let debounce_ms = i64::try_from(settings.debounce().as_millis()).unwrap_or(i64::MAX);
    store
        .apply_scan(
            seen,
            absent,
            now_ms(),
            debounce_ms,
            process,
            ScanCoverage {
                direct: direct.complete,
                own: authored.is_ok(),
            },
        )
        .await?;
    if !direct.complete {
        return Err(incomplete_search("search prs"));
    }
    authored
}

fn incomplete_search(operation: &str) -> Error {
    Error::Command {
        program: "gh",
        args: operation.into(),
        detail: "incomplete results: search limit reached or invalid entries".into(),
    }
}

async fn missing<H: Gh>(
    gh: &H,
    known: &[KnownTarget],
    hits: &[DirectRequest],
    seen: &[Observation<SeenRequest>],
) -> Vec<Observation<(PrRef, Absent)>> {
    let mut rows = Vec::new();
    for target in known {
        if (target.own_author.is_some() && target.tracking == "tracked")
            || hits.iter().any(|hit| hit.pr == target.pr)
            || seen.iter().any(|s| s.value.pr == target.pr)
        {
            continue;
        }
        let started = now_ms();
        let observed = classify(crate::gh::verified_view(gh, &target.pr).await);
        rows.push(Observation::new(started, (target.pr.clone(), observed)));
    }
    rows
}

fn classify(view: Result<PrMeta, Error>) -> Absent {
    match view {
        Err(_) => Absent::Skip,
        Ok(meta) if closed(&meta.state) => Absent::Closed {
            head_sha: Some(meta.head_sha),
        },
        Ok(meta) => Absent::Open {
            is_draft: meta.is_draft,
            head_sha: Some(meta.head_sha),
        },
    }
}

fn closed(state: &str) -> bool {
    state.eq_ignore_ascii_case("closed") || state.eq_ignore_ascii_case("merged")
}

async fn present<H: Gh>(
    gh: &H,
    known: &[KnownTarget],
    hits: &[DirectRequest],
) -> (
    Vec<Observation<SeenRequest>>,
    Vec<Observation<(PrRef, Absent)>>,
) {
    let mut seen = Vec::new();
    let mut later = Vec::new();
    for hit in hits {
        if !wanted(known, hit) {
            seen.push(Observation::new(now_ms(), from_search(hit)));
            continue;
        }
        let started = now_ms();
        let request = match crate::gh::verified_view(gh, &hit.pr).await {
            Err(_) => from_search(hit),
            Ok(meta) if closed(&meta.state) => {
                later.push(Observation::new(
                    started,
                    (hit.pr.clone(), classify(Ok(meta))),
                ));
                continue;
            }
            Ok(meta) => SeenRequest {
                own_author: None,
                pr: hit.pr.clone(),
                is_draft: meta.is_draft,
                head_sha: Some(meta.head_sha),
            },
        };
        seen.push(Observation::new(started, request));
    }
    (seen, later)
}

fn from_search(hit: &DirectRequest) -> SeenRequest {
    SeenRequest {
        own_author: None,
        pr: hit.pr.clone(),
        is_draft: hit.is_draft,
        head_sha: None,
    }
}

fn wanted(known: &[KnownTarget], hit: &DirectRequest) -> bool {
    !hit.is_draft
        && !known
            .iter()
            .any(|row| row.pr == hit.pr && row.tracking != "tracked" && row.request_seen)
}
