use super::{TargetStatus, read_status};
use crate::error::Error;
use crate::pr_url::PrRef;
use crate::status::freshness;
use crate::store::{Store, TargetId, now_ms};

pub(super) const COLUMNS: &str = ",
    (SELECT count(*) FROM findings WHERE run_id = picked.id AND severity = 'high'),
    (SELECT count(*) FROM findings WHERE run_id = picked.id AND severity = 'medium'),
    (SELECT count(*) FROM findings WHERE run_id = picked.id AND severity = 'low'),
    (SELECT kind FROM jobs WHERE target_id = t.id AND state = 'running'
     ORDER BY (kind = 'review') DESC, id LIMIT 1),
    picked_draft.id";

pub(crate) struct QueueRow {
    pub label: String,
    pub severity: [i64; 3],
    pub activity: Option<String>,
    pub draft_id: Option<i64>,
    pub tracking: String,
    pub latest: String,
    pub freshness: String,
    pub publication: String,
    pub target_id: TargetId,
    pub pr: PrRef,
}

impl QueueRow {
    pub(crate) fn category(&self) -> usize {
        if self.publication.starts_with("unknown") || self.publication.starts_with("rejected") {
            0
        } else if self.activity.is_some()
            || self.latest == "queued"
            || self.publication == "pending"
        {
            2
        } else if self.latest.starts_with("failed") || self.freshness.starts_with("stale:") {
            0
        } else if self.latest.starts_with("succeeded") && self.publication != "submitted" {
            1
        } else {
            3
        }
    }
}

fn freshness_of(target: &TargetStatus, now: i64) -> String {
    let Some(draft) = target.draft_head.as_deref() else {
        return String::new();
    };
    let known = target
        .known_head
        .as_ref()
        .map(|(head, checked)| (head.as_str(), *checked));
    freshness::stored(draft, known, now)
}

fn queue_row(
    target: TargetStatus,
    now: i64,
    row: &rusqlite::Row<'_>,
) -> rusqlite::Result<QueueRow> {
    let freshness = freshness_of(&target, now);
    Ok(QueueRow {
        severity: [row.get(21)?, row.get(22)?, row.get(23)?],
        activity: row.get(24)?,
        draft_id: row.get(25)?,
        label: target.label,
        tracking: target.tracking,
        latest: target.latest,
        freshness,
        publication: target.publication,
        target_id: target.id,
        pr: target.pr,
    })
}

impl Store {
    pub async fn queue_rows(&self) -> Result<Vec<QueueRow>, Error> {
        let now = now_ms();
        self.call(move |conn| {
            let sql = format!(
                "{} ORDER BY t.id DESC",
                super::status_sql(super::View::Queue)
            );
            let mut statement = conn.prepare(&sql)?;
            statement
                .query_map([], |row| queue_row(read_status(row)?, now, row))?
                .collect()
        })
        .await
    }
}
