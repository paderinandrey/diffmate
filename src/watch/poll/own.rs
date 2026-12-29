use super::{
    Absent, DirectRequest, Gh, KnownTarget, Observation, PrRef, SeenRequest, closed, now_ms,
};
use crate::{
    config::review::Policy,
    error::Error,
    gh::{read_with_timeout, verified_view},
};
use std::collections::BTreeSet;

pub(super) async fn append<H: Gh>(
    gh: &H,
    policy: &Policy,
    known: &[KnownTarget],
    direct: &[DirectRequest],
    seen: &mut Vec<Observation<SeenRequest>>,
    absent: &mut Vec<Observation<(PrRef, Absent)>>,
) -> Result<(), Error> {
    let requested = |pr: &PrRef| direct.iter().any(|r| &r.pr == pr);
    let mut candidates = Vec::new();
    for row in known {
        if row.own_author.is_none() || requested(&row.pr) || row.tracking != "tracked" {
            continue;
        }
        if policy.tracks_own(&row.pr) {
            candidates.push(row.pr.clone());
        } else {
            absent.push(Observation::new(
                now_ms(),
                (row.pr.clone(), Absent::Ineligible),
            ));
        }
    }
    let repos: Vec<_> = policy
        .own_repositories
        .iter()
        .map(|name| name.to_ascii_lowercase())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let mut failure = None;
    for batch in repos.chunks(20) {
        let search = read_with_timeout("own PR search", gh.search_authored(batch)).await?;
        if !search.complete {
            failure = Some(super::incomplete_search("own PR search"));
        }
        for hit in search.hits {
            if policy.tracks_own(&hit.pr)
                && !requested(&hit.pr)
                && !known.iter().any(|t| {
                    t.pr == hit.pr
                        && (t.tracking == "tracked" || t.request_seen || t.own_author.is_some())
                })
                && !candidates.contains(&hit.pr)
            {
                candidates.push(hit.pr);
            }
        }
    }
    if candidates.is_empty() {
        return failure.map_or(Ok(()), Err);
    }
    let login = read_with_timeout("api user", gh.current_login()).await?;
    for pr in candidates {
        let started = now_ms();
        let meta = match verified_view(gh, &pr).await {
            Ok(meta) => meta,
            Err(error) => {
                failure = Some(error);
                continue;
            }
        };
        let observed = if closed(&meta.state) {
            Absent::Closed {
                head_sha: Some(meta.head_sha),
            }
        } else if meta.is_owned_open(&login) {
            seen.push(Observation::new(
                started,
                SeenRequest {
                    pr,
                    is_draft: meta.is_draft,
                    head_sha: Some(meta.head_sha),
                    own_author: Some(login.clone()),
                },
            ));
            continue;
        } else {
            Absent::Ineligible
        };
        absent.push(Observation::new(started, (pr, observed)));
    }
    failure.map_or(Ok(()), Err)
}
