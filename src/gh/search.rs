mod parse;

#[cfg(test)]
mod tests;

use super::SearchResults;
use crate::error::Error;
use std::future::Future;

const PAGE: usize = 100;
const CAP: usize = 1_000;

pub(super) fn search_args(limit: usize, qualifier: &str) -> [String; 8] {
    [
        "search".into(),
        "prs".into(),
        qualifier.into(),
        "--state=open".into(),
        "--limit".into(),
        limit.to_string(),
        "--json".into(),
        "number,repository,url,isDraft,state".into(),
    ]
}

pub(super) async fn search_review_requested<T, F, Fut>(
    state: &mut T,
    mut fetch: F,
) -> Result<SearchResults, Error>
where
    F: FnMut(&mut T, usize) -> Fut + Send,
    Fut: Future<Output = Result<Vec<u8>, Error>> + Send,
{
    let mut limit = PAGE;
    loop {
        let page = parse::parse_page(&fetch(state, limit).await?)?;
        if page.len != limit || limit == CAP {
            return Ok(SearchResults {
                complete: page.len < limit && page.kept.len() == page.len,
                hits: page.kept,
            });
        }
        limit += PAGE;
    }
}
