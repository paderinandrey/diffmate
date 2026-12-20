use super::Store;
use crate::error::Error;
use crate::store::TargetId;
use rusqlite::{Connection, OptionalExtension, params};

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct DraftFinding {
    pub id: String,
    pub path: Option<String>,
    pub line: Option<i64>,
    pub side: Option<String>,
    pub severity: String,
    pub title: String,
    pub body: String,
    pub decision: String,
    pub hint: Option<String>,
}

pub(crate) struct DraftView {
    pub id: i64,
    pub head: String,
    pub diff_truncated: bool,
    pub findings: Vec<DraftFinding>,
    pub limitation: Option<String>,
    pub future: Vec<String>,
    pub included: bool,
    pub freshness: String,
}

impl DraftFinding {
    pub(crate) fn anchor(&self) -> std::borrow::Cow<'_, str> {
        match (&self.path, self.line) {
            (Some(path), Some(line)) => format!("{path}:{line}").into(),
            (Some(path), None) => path.as_str().into(),
            (None, _) => "(no file)".into(),
        }
    }
}

fn read_finding(row: &rusqlite::Row<'_>) -> rusqlite::Result<DraftFinding> {
    Ok(DraftFinding {
        id: row.get(7)?,
        path: row.get(2)?,
        line: row.get(3)?,
        side: row.get(9)?,
        severity: row.get(1)?,
        title: row.get(4)?,
        body: row.get(5)?,
        decision: row.get(6)?,
        hint: row.get(8)?,
    })
}

pub(crate) fn findings(conn: &Connection, draft: i64) -> rusqlite::Result<Vec<DraftFinding>> {
    let mut stmt = conn.prepare("SELECT ordinal, severity, path, line, title, body, decision, id,
                        (SELECT p.decision FROM findings p WHERE p.id = findings.previous_finding_id), side
                 FROM findings WHERE draft_id = ?1 ORDER BY (line IS NULL OR path IS NULL), ordinal")?;
    stmt.query_map([draft], read_finding)?.collect()
}

impl DraftView {
    pub(crate) fn same_content(&self, other: &Self) -> bool {
        self.id == other.id
            && self.diff_truncated == other.diff_truncated
            && self.findings == other.findings
            && self.limitation == other.limitation
            && self.future == other.future
            && self.included == other.included
    }
}

pub(crate) fn improvements(value: &str) -> rusqlite::Result<Vec<String>> {
    serde_json::from_str(value).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(2, rusqlite::types::Type::Text, Box::new(error))
    })
}

impl Store {
    #[cfg(test)]
    pub(crate) async fn displayed_draft(&self, target: TargetId) -> std::sync::Arc<DraftView> {
        self.latest_draft(target).await.unwrap().unwrap().into()
    }

    pub async fn latest_result_draft(&self, target: TargetId) -> Result<Option<i64>, Error> {
        self.call(move |conn| {
            let sql = format!(
                "SELECT d.id FROM targets t JOIN drafts d ON d.run_id = {} WHERE t.id = ?1",
                super::LAST_RESULT
            );
            conn.query_row(&sql, [target], |row| row.get(0)).optional()
        })
        .await
    }

    pub async fn latest_draft(&self, target: TargetId) -> Result<Option<DraftView>, Error> {
        let now = crate::store::now_ms();
        self.call(move |conn| {
            let sql = format!(
                "SELECT d.id, d.limitation, d.future_improvements, d.limitation_included,
                        r.head_sha, t.head_sha, t.head_checked_at,
                        EXISTS(SELECT 1 FROM json_each(r.warnings) WHERE value = ?2)
                 FROM targets t
                 JOIN runs r ON r.id = {} AND r.target_id = t.id
                 JOIN drafts d ON d.run_id = r.id
                 WHERE t.id = ?1 AND r.state = 'succeeded'",
                super::draft_run()
            );
            conn.query_row(
                &sql,
                params![target, crate::context::DIFF_TRUNCATED],
                |row| {
                    let id = row.get(0)?;
                    let head: String = row.get(4)?;
                    let known: Option<String> = row.get(5)?;
                    let checked: Option<i64> = row.get(6)?;
                    Ok(DraftView {
                        id,
                        findings: findings(conn, id)?,
                        limitation: row.get(1)?,
                        future: improvements(&row.get::<_, String>(2)?)?,
                        included: row.get(3)?,
                        freshness: crate::status::freshness::stored(
                            &head,
                            known.as_deref().zip(checked),
                            now,
                        ),
                        head,
                        diff_truncated: row.get(7)?,
                    })
                },
            )
            .optional()
        })
        .await
    }
}
