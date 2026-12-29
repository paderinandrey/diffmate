mod actions;
pub(crate) use actions::{Access, Action};
mod checks;
mod discussion;
mod meta;
mod reviews;
mod search;
mod threads;
pub(crate) mod transient;

use crate::error::Error;
use crate::pr_url::PrRef;
use crate::proc::run_tool;
use crate::procenv::{InheritedEnv, Pairs};
use std::ffi::OsStr;
use std::future::Future;
use tokio::process::Command;

pub(crate) use reviews::{CreatedReview, InlineComment, ListedReview, ReviewRequest};
pub(crate) use threads::{CommentLink, ThreadState};

pub(crate) use checks::{ANNOTATION_LIMIT, Annotation, CheckRun, CheckRuns};
pub(crate) use discussion::{Comment, Discussion, Review, Thread};
pub(crate) use meta::PrMeta;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DirectRequest {
    pub pr: PrRef,
    pub is_draft: bool,
}

#[derive(Clone)]
pub(crate) struct SearchResults {
    pub hits: Vec<DirectRequest>,
    pub complete: bool,
}

pub(crate) trait Gh {
    fn pr_view(&self, pr: &PrRef) -> impl Future<Output = Result<PrMeta, Error>> + Send;
    fn discussion(&self, pr: &PrRef) -> impl Future<Output = Result<Discussion, Error>> + Send;
    fn check_runs(
        &self,
        pr: &PrRef,
        sha: &str,
    ) -> impl Future<Output = Result<CheckRuns, Error>> + Send;
    fn annotations(
        &self,
        pr: &PrRef,
        check_run_id: u64,
    ) -> impl Future<Output = Result<Vec<Annotation>, Error>> + Send;
    fn search_review_requested(&self) -> impl Future<Output = Result<SearchResults, Error>> + Send
    where
        Self: Sized,
    {
        unsupported(self)
    }
    fn search_authored(
        &self,
        repos: &[String],
    ) -> impl Future<Output = Result<SearchResults, Error>> + Send
    where
        Self: Sized,
    {
        let _ = repos;
        unsupported(self)
    }
    fn current_login(&self) -> impl Future<Output = Result<String, Error>> + Send
    where
        Self: Sized,
    {
        unsupported(self)
    }
    fn list_my_reviews(
        &self,
        pr: &PrRef,
    ) -> impl Future<Output = Result<Vec<ListedReview>, Error>> + Send
    where
        Self: Sized,
    {
        let _ = pr;
        unsupported(self)
    }
    fn thread_client(&self) -> impl Future<Output = Result<Option<Self>, Error>> + Send
    where
        Self: Sized,
    {
        unsupported(self)
    }
    fn update_thread(
        &self,
        id: &str,
        action: &Action,
    ) -> impl Future<Output = Result<(), Error>> + Send
    where
        Self: Sized,
    {
        let _ = (id, action);
        unsupported(self)
    }
    fn create_review(
        &self,
        pr: &PrRef,
        review: &ReviewRequest,
    ) -> impl Future<Output = Result<CreatedReview, Error>> + Send
    where
        Self: Sized,
    {
        let _ = (pr, review);
        unsupported(self)
    }
    fn review_comment_threads(
        &self,
        pr: &PrRef,
        review_id: &str,
    ) -> impl Future<Output = Result<Vec<CommentLink>, Error>> + Send
    where
        Self: Sized,
    {
        let _ = (pr, review_id);
        unsupported(self)
    }
    fn thread_resolved(
        &self,
        pr: &PrRef,
    ) -> impl Future<Output = Result<Vec<ThreadState>, Error>> + Send
    where
        Self: Sized,
    {
        let _ = pr;
        unsupported(self)
    }
}

pub(crate) const READ_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5);

pub(crate) async fn read_with_timeout<T>(
    operation: &str,
    read: impl Future<Output = Result<T, Error>>,
) -> Result<T, Error> {
    tokio::time::timeout(READ_TIMEOUT, read)
        .await
        .map_err(|_| Error::Command {
            program: "gh",
            args: operation.into(),
            detail: format!("timed out after {}s", READ_TIMEOUT.as_secs()),
        })?
}

pub(crate) async fn verified_view(gh: &impl Gh, pr: &PrRef) -> Result<PrMeta, Error> {
    let meta = read_with_timeout("pr view", gh.pr_view(pr)).await?;
    meta.verify_target(pr)?;
    Ok(meta)
}

fn publication_unavailable(source: &impl Sized) -> Error {
    let _ = source;
    Error::Command {
        program: "gh",
        args: String::new(),
        detail: "publication is not available on this gh".into(),
    }
}

fn unsupported<T>(source: &impl Sized) -> impl Future<Output = Result<T, Error>> + Send {
    let error = publication_unavailable(source);
    async move { Err(error) }
}

pub(crate) struct GhCli {
    env: Pairs,
}

impl GhCli {
    pub fn new(env: &InheritedEnv) -> GhCli {
        let mut vars = env.tool_env();
        for (name, value) in [
            ("GH_PROMPT_DISABLED", "1"),
            ("GH_NO_UPDATE_NOTIFIER", "1"),
            ("NO_COLOR", "1"),
        ] {
            vars.push((name.into(), value.into()));
        }
        GhCli { env: vars }
    }

    pub(crate) fn command(&self, args: impl IntoIterator<Item = impl AsRef<OsStr>>) -> Command {
        let mut command = Command::new("gh");
        command.args(args).env_clear();
        command.envs(self.env.iter().map(|(name, value)| (name, value)));
        command
    }
}

impl Gh for GhCli {
    async fn pr_view(&self, pr: &PrRef) -> Result<PrMeta, Error> {
        let url = pr.web_url();
        let args = ["pr", "view", url.as_str(), "--json", meta::FIELDS];
        let stdout = Box::pin(run_tool("gh", self.command(args))).await?;
        meta::parse(&stdout)
    }

    async fn discussion(&self, pr: &PrRef) -> Result<Discussion, Error> {
        discussion::fetch(self, pr).await
    }

    async fn check_runs(&self, pr: &PrRef, sha: &str) -> Result<CheckRuns, Error> {
        checks::runs(self, pr, sha).await
    }

    async fn annotations(&self, pr: &PrRef, check_run_id: u64) -> Result<Vec<Annotation>, Error> {
        checks::annotations(self, pr, check_run_id).await
    }

    async fn search_review_requested(&self) -> Result<SearchResults, Error> {
        let mut gh = self;
        search::search_review_requested(&mut gh, |gh, limit| {
            let command = gh.command(search::search_args(limit, "user-review-requested:@me"));
            async move { run_tool("gh", command).await }
        })
        .await
    }

    async fn search_authored(&self, repos: &[String]) -> Result<SearchResults, Error> {
        let mut gh = self;
        search::search_review_requested(&mut gh, |gh, limit| {
            let mut command = gh.command(search::search_args(limit, "author:@me"));
            for repo in repos {
                command.args(["--repo", repo]);
            }
            async move { run_tool("gh", command).await }
        })
        .await
    }

    async fn current_login(&self) -> Result<String, Error> {
        reviews::current_login(self).await
    }

    async fn list_my_reviews(&self, pr: &PrRef) -> Result<Vec<ListedReview>, Error> {
        reviews::list_my_reviews(self, pr).await
    }

    async fn thread_client(&self) -> Result<Option<Self>, Error> {
        actions::bind(self).await.map(Some)
    }

    async fn update_thread(&self, id: &str, action: &Action) -> Result<(), Error> {
        actions::send(self, id, action).await
    }
    async fn create_review(
        &self,
        pr: &PrRef,
        review: &ReviewRequest,
    ) -> Result<CreatedReview, Error> {
        reviews::create_review(self, pr, review).await
    }

    async fn review_comment_threads(
        &self,
        pr: &PrRef,
        review_id: &str,
    ) -> Result<Vec<CommentLink>, Error> {
        threads::comments(self, pr, review_id).await
    }

    async fn thread_resolved(&self, pr: &PrRef) -> Result<Vec<ThreadState>, Error> {
        threads::statuses(self, pr).await
    }
}
