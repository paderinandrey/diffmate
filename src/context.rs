mod caps;
mod ci;
mod discussion;
mod files;
mod pr;
mod previous;
mod rules;
#[cfg(test)]
mod tests;

use crate::error::Error;
use crate::gh::{Gh, PrMeta};
use crate::git::Git;
use crate::paths::create_private_dir_async;
use crate::pr_url::PrRef;
use crate::store::records::Revision;
use crate::store::{RunId, Store, TargetId};
use caps::{DIFF_CAP, cap_diff};
pub(crate) use files::put;
use std::collections::HashSet;
use std::path::Path;

pub(crate) use discussion::thread_snapshot;
pub(crate) use files::write_prompt;

pub(crate) const DIFF_TRUNCATED: &str = "diff.patch was truncated; the agent saw only part of it";

pub(crate) struct ContextInputs<'a, G, H> {
    pub dir: &'a Path,
    pub pr: &'a PrRef,
    pub meta: &'a PrMeta,
    pub revision: &'a Revision,
    pub diff: Vec<u8>,
    pub repo: &'a Path,
    pub target: TargetId,
    pub run: RunId,
    pub git: &'a G,
    pub gh: &'a H,
    pub store: &'a Store,
}

pub(crate) struct WrittenContext {
    pub diff_as_written: Vec<u8>,
    pub threads: Option<crate::store::records::Threads>,
    pub previous_ids: HashSet<String>,
    pub warnings: Vec<String>,
}

fn note_truncation(warnings: &mut Vec<String>, name: &str, content: impl AsRef<[u8]>) {
    if content.as_ref().starts_with(b"TRUNCATED:") {
        warnings.push(format!(
            "{name} was truncated; the agent saw only part of it"
        ));
    }
}

pub(crate) async fn write<G: Git, H: Gh>(
    inputs: ContextInputs<'_, G, H>,
) -> Result<WrittenContext, Error> {
    let made = create_private_dir_async(inputs.dir.to_path_buf()).await;
    made.map_err(Error::io("create context directory"))?;
    let mut warnings = Vec::new();
    let pr_md = pr::render(inputs.pr, inputs.meta, inputs.revision);
    note_truncation(&mut warnings, "pr.md", &pr_md);
    put(&inputs.dir.join("pr.md"), pr_md).await?;
    let diff_as_written = cap_diff(&inputs.diff, DIFF_CAP);
    if inputs.diff.len() > DIFF_CAP {
        warnings.push(DIFF_TRUNCATED.to_owned());
    }
    put(&inputs.dir.join("diff.patch"), &diff_as_written).await?;
    let merge_base = inputs.revision.merge_base_sha.as_str();
    let at = (inputs.repo, merge_base);
    rules::write(inputs.git, at, inputs.dir, &mut warnings).await?;
    let (discussion, threads) =
        discussion::collect(inputs.gh, inputs.pr, &inputs.revision.head_sha).await;
    note_truncation(&mut warnings, "discussion.md", &discussion);
    put(&inputs.dir.join("discussion.md"), discussion).await?;
    let head = inputs.revision.head_sha.as_str();
    let ci = ci::text(inputs.gh, inputs.pr, head).await;
    note_truncation(&mut warnings, "ci.md", &ci);
    put(&inputs.dir.join("ci.md"), ci).await?;
    let ids = (inputs.target, inputs.run);
    let previous_ids = previous::write(inputs.dir, inputs.store, inputs.gh, inputs.pr, ids).await?;
    Ok(WrittenContext {
        diff_as_written,
        threads,
        previous_ids,
        warnings,
    })
}
