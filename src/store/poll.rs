use super::Store;
use crate::app::ProcessInfo;
use crate::error::Error;
use crate::pr_url::PrRef;
use rusqlite::TransactionBehavior;

mod known;
mod preflight;
pub(crate) use preflight::Admission;
mod schedule;
#[cfg(test)]
mod tests;
mod tracking;

pub(crate) struct ScanCoverage {
    pub direct: bool,
    pub own: bool,
}

pub(crate) struct Observation<T> {
    pub started: i64,
    pub value: T,
}

impl<T> Observation<T> {
    pub fn new(started: i64, value: T) -> Self {
        Self { started, value }
    }
}

pub(crate) struct SeenRequest {
    pub own_author: Option<String>,
    pub pr: PrRef,
    pub is_draft: bool,
    pub head_sha: Option<String>,
}

pub(crate) enum Absent {
    Ineligible,
    Skip,
    Closed {
        head_sha: Option<String>,
    },
    Open {
        is_draft: bool,
        head_sha: Option<String>,
    },
}

pub(crate) struct KnownTarget {
    pub own_author: Option<String>,
    pub pr: PrRef,
    pub tracking: String,
    pub request_seen: bool,
    #[cfg_attr(not(test), allow(dead_code))]
    pub queued_head: Option<String>,
}

impl Store {
    pub async fn poll_targets(&self) -> Result<Vec<KnownTarget>, Error> {
        self.call(known::known).await
    }

    pub async fn discard(&self, pr: &PrRef) -> Result<(), Error> {
        let pr = pr.clone();
        self.call(move |conn| {
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            tracking::discard(&tx, &pr, super::now_ms())?;
            tx.commit()
        })
        .await
    }

    #[cfg(test)]
    pub async fn apply_poll(
        &self,
        seen: Vec<SeenRequest>,
        absent: Vec<(PrRef, Absent)>,
        now_ms: i64,
        debounce_ms: i64,
        process: &ProcessInfo,
    ) -> Result<(), Error> {
        let seen = seen
            .into_iter()
            .map(|s| Observation::new(now_ms, s))
            .collect();
        let absent = absent
            .into_iter()
            .map(|a| Observation::new(now_ms, a))
            .collect();
        self.apply_observations(seen, absent, now_ms, debounce_ms, process)
            .await
    }

    #[cfg(test)]
    pub async fn apply_observations(
        &self,
        seen: Vec<Observation<SeenRequest>>,
        absent: Vec<Observation<(PrRef, Absent)>>,
        now_ms: i64,
        debounce_ms: i64,
        process: &ProcessInfo,
    ) -> Result<(), Error> {
        self.apply_scan(
            seen,
            absent,
            now_ms,
            debounce_ms,
            process,
            ScanCoverage {
                direct: true,
                own: true,
            },
        )
        .await
    }

    pub async fn apply_scan(
        &self,
        seen: Vec<Observation<SeenRequest>>,
        absent: Vec<Observation<(PrRef, Absent)>>,
        now_ms: i64,
        debounce_ms: i64,
        process: &ProcessInfo,
        coverage: ScanCoverage,
    ) -> Result<(), Error> {
        let (pid, started) = (process.pid, process.started_at_ms);
        self.call(move |conn| {
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            tracking::apply(&tx, &seen, &absent, now_ms, coverage.direct)?;
            schedule::apply(&tx, &seen, &absent, now_ms, debounce_ms, pid, started)?;
            if coverage.direct && coverage.own {
                let direct = seen.iter().filter(|s| s.value.own_author.is_none()).count();
                super::activity::poll::success(&tx, now_ms, direct)?;
            }
            tx.commit()
        })
        .await
    }

    pub async fn observe_review_head(
        &self,
        target: super::TargetId,
        head: &str,
        closed: bool,
    ) -> Result<(), Error> {
        let head = head.to_owned();
        self.call(move |conn| {
            let now = super::now_ms();
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            tx.execute(
                "UPDATE targets SET head_sha = ?1, head_checked_at = ?2 WHERE id = ?3",
                rusqlite::params![head, now, target],
            )?;
            if closed {
                tracking::close(&tx, target, now, false)?;
            } else {
                super::targets::clear_ref_cleanup(&tx, target)?;
            }
            tx.commit()
        })
        .await
    }

    pub async fn schedule_after_run(
        &self,
        target: super::TargetId,
        now_ms: i64,
        debounce_ms: i64,
        process: &ProcessInfo,
        hold: bool,
    ) -> Result<(), Error> {
        let (pid, started) = (process.pid, process.started_at_ms);
        self.call(move |conn| {
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            schedule::after_run(&tx, target, now_ms, debounce_ms, pid, started, hold)?;
            tx.commit()
        })
        .await
    }
}
