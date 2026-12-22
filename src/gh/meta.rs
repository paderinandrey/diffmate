use crate::error::Error;
use serde::Deserialize;

pub(super) const FIELDS: &str = "number,url,title,body,author,baseRefName,baseRefOid,headRefName,headRefOid,isCrossRepository,state,isDraft";

pub(crate) struct PrMeta {
    pub number: u64,
    pub url: String,
    pub title: String,
    pub body: String,
    pub author: Option<String>,
    pub base_ref: String,
    pub base_sha: Option<String>,
    pub head_ref: String,
    pub head_sha: String,
    pub is_cross_repository: bool,
    pub state: String,
    pub is_draft: bool,
}

impl PrMeta {
    pub fn is_owned_open(&self, login: &str) -> bool {
        self.state.eq_ignore_ascii_case("open")
            && !login.is_empty()
            && self
                .author
                .as_deref()
                .is_some_and(|author| author.eq_ignore_ascii_case(login))
    }

    pub fn merged(&self) -> bool {
        self.state.eq_ignore_ascii_case("merged")
    }

    pub fn verify_target(&self, expected: &crate::pr_url::PrRef) -> Result<(), Error> {
        let pr = crate::pr_url::parse(&self.url)?;
        if pr != *expected || self.number != pr.number {
            return Err(Error::Canonical(pr.label()));
        }
        Ok(())
    }
}

#[derive(Deserialize)]
pub(super) struct Author {
    pub login: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Raw {
    number: u64,
    url: String,
    title: String,
    body: Option<String>,
    author: Option<Author>,
    base_ref_name: String,
    base_ref_oid: Option<String>,
    head_ref_name: String,
    head_ref_oid: String,
    is_cross_repository: bool,
    state: String,
    #[serde(default)]
    is_draft: bool,
}

impl From<Raw> for PrMeta {
    fn from(raw: Raw) -> PrMeta {
        PrMeta {
            number: raw.number,
            url: raw.url,
            title: raw.title,
            body: raw.body.unwrap_or_default(),
            author: raw.author.map(|a| a.login),
            base_ref: raw.base_ref_name,
            base_sha: raw.base_ref_oid,
            head_ref: raw.head_ref_name,
            head_sha: raw.head_ref_oid,
            is_cross_repository: raw.is_cross_repository,
            state: raw.state,
            is_draft: raw.is_draft,
        }
    }
}

#[cfg(test)]
mod tests;

pub(super) fn parse(stdout: &[u8]) -> Result<PrMeta, Error> {
    Ok(serde_json::from_slice::<Raw>(stdout)?.into())
}
