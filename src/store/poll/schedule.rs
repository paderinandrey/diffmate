use super::tracking;
use super::{Absent, Observation, SeenRequest};
use crate::pr_url::PrRef;
use crate::store::TargetId;
use rusqlite::Transaction;

mod rows;
mod write;
pub(super) use rows::attempted;
use rows::{consider, tracked};
pub(super) use write::retarget;
use write::{hold, release};

struct When {
    now: i64,
    debounce: i64,
    pid: u32,
    started: i64,
}

pub(super) fn apply(
    tx: &Transaction,
    seen: &[Observation<SeenRequest>],
    absent: &[Observation<(PrRef, Absent)>],
    now: i64,
    debounce: i64,
    pid: u32,
    started: i64,
) -> rusqlite::Result<()> {
    let when = When {
        now,
        debounce,
        pid,
        started,
    };
    for observation in seen {
        let row = &observation.value;
        if let Some(id) = tracking::target_id(tx, &row.pr)? {
            let head = write::note(
                tx,
                id,
                row.head_sha.as_deref(),
                observation.started,
                when.now,
            )?;
            arm(tx, id, row.is_draft, head.as_deref(), &when)?;
        }
    }
    for observation in absent {
        let (pr, kind) = &observation.value;
        let Some(id) = tracking::target_id(tx, pr)? else {
            continue;
        };
        let head = write::note(tx, id, observed(kind), observation.started, when.now)?;
        if let Absent::Open { is_draft, .. } = kind {
            arm(tx, id, *is_draft, head.as_deref(), &when)?;
        }
    }
    Ok(())
}

fn observed(kind: &Absent) -> Option<&str> {
    match kind {
        Absent::Skip | Absent::Ineligible => None,
        Absent::Closed { head_sha } | Absent::Open { head_sha, .. } => head_sha.as_deref(),
    }
}

pub(super) fn after_run(
    tx: &Transaction,
    target: TargetId,
    now: i64,
    debounce: i64,
    pid: u32,
    started: i64,
    hold_follow: bool,
) -> rusqlite::Result<()> {
    if !tracked(tx, target)? {
        return Ok(());
    }
    let head: Option<String> = tx.query_row(
        "SELECT head_sha FROM targets WHERE id = ?1",
        [target],
        |row| row.get(0),
    )?;
    let Some(head) = head else {
        return Ok(());
    };
    let when = When {
        now,
        debounce,
        pid,
        started,
    };
    consider(tx, target, &head, &when)?;
    if hold_follow {
        hold(tx, target, &when)?;
    }
    Ok(())
}

fn arm(
    tx: &Transaction,
    target: TargetId,
    draft: bool,
    head: Option<&str>,
    when: &When,
) -> rusqlite::Result<()> {
    if draft {
        return hold(tx, target, when);
    }
    let Some(head) = head else {
        return Ok(());
    };
    if !tracked(tx, target)? {
        return Ok(());
    }
    release(tx, target, when)?;
    consider(tx, target, head, when)
}
