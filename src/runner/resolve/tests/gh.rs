use std::future::{Ready, ready};
type Done<T> = Ready<Result<T, Error>>;

use crate::error::Error;
use crate::gh::{Annotation, CheckRuns, DirectRequest, Discussion, Gh, PrMeta};
use crate::pr_url::PrRef;

pub(super) struct FakeGh {
    pub state: &'static str,
    pub draft: bool,
    pub head: &'static str,
}

impl Default for FakeGh {
    fn default() -> Self {
        Self {
            state: "OPEN",
            draft: false,
            head: "new-head",
        }
    }
}

#[allow(refining_impl_trait)]
impl Gh for FakeGh {
    fn pr_view(&self, pr: &PrRef) -> Done<PrMeta> {
        ready(Ok(PrMeta {
            number: pr.number,
            url: pr.web_url(),
            title: "changed".into(),
            body: String::new(),
            author: Some("owner".into()),
            base_ref: "new-main".into(),
            head_ref: "branch".into(),
            head_sha: self.head.into(),
            base_sha: None,
            is_cross_repository: false,
            state: self.state.into(),
            is_draft: self.draft,
        }))
    }
    fn current_login(&self) -> Done<String> {
        ready(Ok("owner".into()))
    }
    fn discussion(&self, _: &PrRef) -> Done<Discussion> {
        unreachable!()
    }
    fn check_runs(&self, _: &PrRef, _: &str) -> Done<CheckRuns> {
        unreachable!()
    }
    fn annotations(&self, _: &PrRef, _: u64) -> Done<Vec<Annotation>> {
        unreachable!()
    }
    fn search_review_requested(&self) -> Done<Vec<DirectRequest>> {
        ready(Ok(Vec::new()))
    }
}
