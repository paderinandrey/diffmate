use crate::{crash::crash_point, error::Error, gh::PrMeta, git::Git, store::records::Revision};
use std::path::Path;

pub(super) async fn resolve(
    git: &impl Git,
    repo: &Path,
    number: u64,
    meta: &PrMeta,
) -> Result<Revision, Error> {
    let base = meta
        .base_sha
        .as_deref()
        .ok_or(Error::Merged("GitHub omitted the historical base SHA"))?;
    git.fetch_merged(repo, number, base).await?;
    crash_point!("fetched");
    let prefix = format!("refs/diffmate/pull/{number}");
    let head = git.rev_parse(repo, &format!("{prefix}/head")).await?;
    let tip = git.rev_parse(repo, &format!("{prefix}/base")).await?;
    if head != meta.head_sha || tip != base {
        return Err(Error::Merged("fetched commits do not match GitHub"));
    }
    let merge_base_sha = git.merge_base(repo, &tip, &head).await?;
    if merge_base_sha == head {
        return Err(Error::Merged("historical comparison is empty"));
    }
    Ok(Revision {
        head_sha: head,
        merge_base_sha,
        base_tip_sha: tip,
        base_ref: meta.base_ref.clone(),
    })
}
