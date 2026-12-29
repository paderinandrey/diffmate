use super::{Absent, Observation, SeenRequest};
use crate::pr_url::PrRef;
use crate::store::TargetId;
use rusqlite::{OptionalExtension, Transaction, params};

pub(super) fn discard(tx: &Transaction, pr: &PrRef, now: i64) -> rusqlite::Result<()> {
    let id = upsert(tx, pr, now)?;
    tx.execute(
        "UPDATE targets SET tracking = 'untracked', request_seen = 1, own_discarded = 1 WHERE id = ?1",
        [id],
    )?;
    stop_automatic(tx, id, now, "target discarded")
}

fn stop_automatic(tx: &Transaction, id: TargetId, now: i64, reason: &str) -> rusqlite::Result<()> {
    tx.execute(
        "UPDATE jobs SET state = CASE state WHEN 'queued' THEN 'cancelled' ELSE state END,
         failure_reason = coalesce(failure_reason, ?3), next_attempt_at = NULL, updated_at = ?2
         WHERE target_id = ?1 AND kind = 'review' AND origin = 'automatic'
         AND state IN ('queued', 'running')",
        params![id, now, reason],
    )
    .map(drop)
}

pub(super) fn apply(
    tx: &Transaction,
    seen: &[Observation<SeenRequest>],
    absent: &[Observation<(PrRef, Absent)>],
    now: i64,
    direct_complete: bool,
) -> rusqlite::Result<()> {
    for observation in seen {
        let row = &observation.value;
        see(tx, row, now)?;
    }
    for observation in absent {
        let (pr, kind) = &observation.value;
        miss(tx, pr, kind, now, direct_complete)?;
    }
    Ok(())
}

pub(super) fn target_id(tx: &Transaction, pr: &PrRef) -> rusqlite::Result<Option<TargetId>> {
    let number = number(pr)?;
    tx.query_row(
        "SELECT id FROM targets WHERE owner = ?1 AND repo = ?2 AND number = ?3",
        params![pr.owner, pr.repo, number],
        |row| row.get(0),
    )
    .optional()
}

fn see(tx: &Transaction, row: &SeenRequest, now: i64) -> rusqlite::Result<()> {
    let id = upsert(tx, &row.pr, now)?;
    crate::store::targets::clear_ref_cleanup(tx, id)?;
    let changed = if let Some(author) = &row.own_author {
        tx.execute(
            "UPDATE targets SET tracking='tracked', own_author=?2, watch_for_closure=0
             WHERE id=?1 AND tracking='untracked' AND own_discarded=0 AND request_seen=0",
            params![id, author],
        )?
    } else {
        tx.execute(
            "UPDATE targets SET tracking='tracked', request_seen=1, own_author=NULL, own_discarded=0, watch_for_closure=0
             WHERE id=?1 AND request_seen=0",
            [id],
        )?
    };
    if changed == 1 {
        crate::store::activity::poll::request(tx, id, now, row.is_draft, row.own_author.is_some())?;
    }
    Ok(())
}

fn miss(
    tx: &Transaction,
    pr: &PrRef,
    kind: &Absent,
    now: i64,
    direct_complete: bool,
) -> rusqlite::Result<()> {
    let Some(id) = target_id(tx, pr)? else {
        return Ok(());
    };
    match kind {
        Absent::Skip => Ok(()),
        Absent::Ineligible => revoke(tx, id, now),
        Absent::Closed { .. } => close(tx, id, now, direct_complete),
        Absent::Open { .. } => {
            crate::store::targets::clear_ref_cleanup(tx, id)?;
            if direct_complete {
                tx.execute("UPDATE targets SET request_seen = 0 WHERE id = ?1", [id])?;
            }
            Ok(())
        }
    }
}

pub(super) fn revoke(tx: &Transaction, id: TargetId, now: i64) -> rusqlite::Result<()> {
    let removed = tx.execute(
        "UPDATE targets SET tracking='untracked',request_seen=0,own_author=NULL,watch_for_closure=1
        WHERE id=?1 AND own_author IS NOT NULL AND tracking='tracked'",
        [id],
    )?;
    if removed > 0 {
        stop_automatic(tx, id, now, "own PR review no longer enabled")?;
    }
    Ok(())
}

pub(super) fn close(
    tx: &Transaction,
    id: TargetId,
    now: i64,
    direct_complete: bool,
) -> rusqlite::Result<()> {
    tx.execute(
        "UPDATE targets SET tracking = 'untracked', own_author = NULL, watch_for_closure=0,
         request_seen = CASE WHEN tracking = 'tracked' OR ?2 THEN 0 ELSE request_seen END
         WHERE id = ?1 AND (tracking = 'tracked' OR own_author IS NOT NULL OR watch_for_closure=1)",
        params![id, direct_complete],
    )?;
    tx.execute(
        "INSERT INTO pending_ref_cleanup (target_id) VALUES (?1) ON CONFLICT DO NOTHING",
        [id],
    )?;
    stop_automatic(tx, id, now, "pull request closed")
}

fn upsert(tx: &Transaction, pr: &PrRef, now: i64) -> rusqlite::Result<TargetId> {
    let number = number(pr)?;
    tx.execute(
        "INSERT INTO targets (owner, repo, number, created_at) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (owner, repo, number) DO NOTHING",
        params![pr.owner, pr.repo, number, now],
    )?;
    target_id(tx, pr)?.ok_or(rusqlite::Error::QueryReturnedNoRows)
}

fn number(pr: &PrRef) -> rusqlite::Result<i64> {
    i64::try_from(pr.number).map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))
}
