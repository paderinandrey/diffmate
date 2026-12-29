use super::Store;
use crate::{agent::FixedFinding, error::Error};
use rusqlite::OptionalExtension;
use std::collections::HashMap;

pub(crate) struct Comparison {
    pub previous: String,
    pub code_base: Option<String>,
    pub missing: Vec<Missing>,
}

pub(crate) struct Missing {
    pub title: String,
    pub path: Option<String>,
    pub decision: String,
    pub evidence: Option<String>,
}

impl Store {
    pub async fn comparison(&self, draft: i64) -> Result<Option<Comparison>, Error> {
        self.call(move |db| {
            let tx = db.transaction()?;
            let sql = "SELECT p.id, p.head_sha, r.head_sha,
                       (SELECT head_sha FROM runs WHERE target_id=r.target_id AND state='succeeded'
                            AND id<r.id AND head_sha<>r.head_sha ORDER BY id DESC LIMIT 1),
                       CASE WHEN json_valid(d.original_output) THEN json_extract(d.original_output,'$.fixed_findings') END
                       FROM drafts d JOIN runs r ON r.id=d.run_id
                       JOIN runs p ON p.target_id=r.target_id AND p.state='succeeded' AND p.id<r.id
                       WHERE d.id=?1 ORDER BY p.id DESC LIMIT 1";
            let Some((prior, previous, head, code_base, fixes)) = tx.query_row(sql, [draft], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?,
                    r.get(3)?, r.get::<_, Option<String>>(4)?))
            }).optional()? else {
                return Ok(None);
            };
            let mut evidence = HashMap::new();
            if previous != head && let Some(json) = fixes {
                let entries: Vec<FixedFinding> = serde_json::from_str(&json).map_err(|error| {
                    rusqlite::Error::FromSqlConversionFailure(4, rusqlite::types::Type::Text, Box::new(error))
                })?;
                for item in entries {
                    if !item.evidence.trim().is_empty() {
                        evidence.insert(item.previous_finding_id, item.evidence);
                    }
                }
            }
            let mut stmt = tx.prepare(
                "SELECT f.id,f.title,f.path,f.decision FROM findings f WHERE f.run_id=?1
                 AND f.id NOT IN (SELECT previous_finding_id FROM findings
                     WHERE run_id=(SELECT run_id FROM drafts WHERE id=?2) AND previous_finding_id IS NOT NULL)
                 ORDER BY f.ordinal")?;
            let missing = stmt.query_map([prior,draft], |row| {
                let id: String = row.get(0)?;
                let decision: String = row.get(3)?;
                Ok(Missing {
                    title: row.get(1)?, path: row.get(2)?,
                    evidence: if decision == "dropped" { None } else { evidence.remove(&id) },
                    decision,
                })
            })?.collect::<rusqlite::Result<_>>()?;
            Ok(Some(Comparison { previous, code_base, missing }))
        }).await
    }
}
