use std::future::{Future, Ready, ready};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use tokio::sync::watch;

use crate::agent::{Agent, AgentOutcome, AgentRequest};
use crate::error::Error;
use crate::gh::{
    Annotation, CheckRuns, CreatedReview, Discussion, Gh, ListedReview, PrMeta, ReviewRequest,
    SearchResults,
};
use crate::pr_url::PrRef;
use crate::store::records::Metrics;

type Done<T> = Ready<Result<T, Error>>;
pub(super) struct Remote {
    pub posts: Arc<AtomicUsize>,
    pub requests: std::sync::Mutex<SearchResults>,
    pub authored: SearchResults,
    pub closed: std::sync::Mutex<Option<PrRef>>,
    pub hang: bool,
    pub slow_search: bool,
    pub slow_view: Option<u64>,
    pub resume: Option<watch::Receiver<bool>>,
}
pub(super) struct Bot {
    pub entered: Option<watch::Sender<bool>>,
    pub release: Option<watch::Receiver<bool>>,
}

fn gone<T>() -> Done<T> {
    ready(Err(Error::Command {
        program: "gh",
        args: "api".into(),
        detail: "unavailable".into(),
    }))
}
pub(super) fn head() -> String {
    "h".repeat(40)
}
fn meta(pr: &PrRef) -> PrMeta {
    PrMeta {
        number: pr.number,
        url: pr.web_url(),
        title: "change".into(),
        body: String::new(),
        author: Some("me".into()),
        base_ref: "main".into(),
        head_ref: "branch".into(),
        head_sha: head(),
        base_sha: None,
        is_cross_repository: false,
        state: "OPEN".into(),
        is_draft: false,
    }
}

#[allow(refining_impl_trait)]
impl Gh for Remote {
    async fn pr_view(&self, pr: &PrRef) -> Result<PrMeta, Error> {
        if self.slow_view == Some(pr.number) {
            tokio::time::sleep(std::time::Duration::from_secs(60)).await;
        }
        let mut meta = meta(pr);
        if self.closed.lock().unwrap().as_ref() == Some(pr) {
            meta.state = "MERGED".into();
        }
        Ok(meta)
    }
    fn discussion(&self, _: &PrRef) -> Done<Discussion> {
        gone()
    }
    fn check_runs(&self, _: &PrRef, _: &str) -> Done<CheckRuns> {
        gone()
    }
    fn annotations(&self, _: &PrRef, _: u64) -> Done<Vec<Annotation>> {
        gone()
    }
    async fn search_review_requested(&self) -> Result<SearchResults, Error> {
        if self.slow_search {
            tokio::time::sleep(std::time::Duration::from_secs(60)).await;
        }
        Ok(self.requests.lock().unwrap().clone())
    }
    fn search_authored(&self, _: &[String]) -> Done<SearchResults> {
        ready(Ok(self.authored.clone()))
    }
    fn current_login(&self) -> Done<String> {
        ready(Ok("me".into()))
    }
    fn list_my_reviews(&self, _: &PrRef) -> Done<Vec<ListedReview>> {
        ready(Ok(Vec::new()))
    }
    fn create_review(
        &self,
        _: &PrRef,
        _: &ReviewRequest,
    ) -> impl Future<Output = Result<CreatedReview, Error>> + Send {
        self.posts.fetch_add(1, Ordering::Relaxed);
        let hang = self.hang;
        let resume = self.resume.clone();
        async move {
            if let Some(mut resume) = resume {
                if resume.wait_for(|go| *go).await.is_err() {
                    std::future::pending::<()>().await;
                }
            } else if hang {
                std::future::pending::<()>().await;
            }
            Ok(CreatedReview { id: "9".into() })
        }
    }
}

impl Agent for Bot {
    async fn run(&self, request: &AgentRequest) -> AgentOutcome {
        let Some(gate) = &self.entered else {
            return finished();
        };
        gate.send_replace(true);
        let mut cancel = request.cancel_receiver().unwrap();
        let Some(release) = &self.release else {
            crate::cancel::cancelled(&mut cancel).await;
            return AgentOutcome::Cancelled {
                metrics: Metrics::default(),
            };
        };
        let mut release = release.clone();
        tokio::select! {
            biased;
            () = crate::cancel::cancelled(&mut cancel) => {
                return AgentOutcome::Cancelled { metrics: Metrics::default() };
            }
            ready = release.wait_for(|go| *go) => {
                if ready.is_err() {
                    return AgentOutcome::Cancelled { metrics: Metrics::default() };
                }
            }
        }
        finished()
    }
}
fn finished() -> AgentOutcome {
    let raw = serde_json::json!({
        "status": "no_findings", "limitation": null,
        "findings": [], "future_improvements": []
    });
    AgentOutcome::Succeeded {
        output: serde_json::from_value(raw.clone()).unwrap(),
        raw,
        metrics: Metrics::default(),
    }
}
