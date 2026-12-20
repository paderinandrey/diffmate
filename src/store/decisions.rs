use super::Store;
use super::status::DraftFinding;
use crate::error::Error;
use rusqlite::{OptionalExtension, params};

fn rejected_decision() -> Error {
    Error::Db(constraint("decision"))
}

fn constraint(detail: &str) -> rusqlite::Error {
    rusqlite::Error::SqliteFailure(
        rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_CONSTRAINT),
        Some(detail.into()),
    )
}

impl Store {
    pub async fn set_decision(&self, finding_id: &str, decision: &str) -> Result<(), Error> {
        if !matches!(decision, "kept" | "dropped" | "undecided") {
            return Err(rejected_decision());
        }
        let finding_id = finding_id.to_string();
        let decision = decision.to_string();
        self.call(move |conn| {
            conn.execute(
                "UPDATE findings SET decision = ?1 WHERE id = ?2",
                params![decision, finding_id],
            )
            .map(drop)
        })
        .await
    }

    pub async fn keep_undecided(&self, draft_id: i64) -> Result<u32, Error> {
        self.call(move |conn| {
            let sql = "UPDATE findings SET decision = 'kept'
                       WHERE draft_id = ?1 AND decision = 'undecided'";
            conn.execute(sql, [draft_id])?;
            Ok(u32::try_from(conn.changes()).unwrap_or(u32::MAX))
        })
        .await
    }

    pub async fn save_finding_text(
        &self,
        original: &DraftFinding,
        title: &str,
        body: &str,
    ) -> Result<Option<String>, Error> {
        let original = original.clone();
        let title = title.to_string();
        let body = body.to_string();
        self.call(move |conn| {
            let sql = "UPDATE findings SET title = ?1, body = ?2,
                       decision = CASE WHEN title = ?1 AND body = ?2 THEN decision ELSE 'edited' END
                       WHERE id = ?3 AND title = ?4 AND body = ?5 AND decision = ?6
                       RETURNING decision";
            conn.query_row(
                sql,
                params![
                    title,
                    body,
                    original.id,
                    original.title,
                    original.body,
                    original.decision
                ],
                |row| row.get(0),
            )
            .optional()
        })
        .await
    }

    pub async fn save_future_improvement(
        &self,
        draft_id: i64,
        index: usize,
        original: &str,
        text: &str,
    ) -> Result<bool, Error> {
        let path = format!("$[{index}]");
        let original = original.to_string();
        let text = text.to_string();
        self.call(move |conn| {
            let sql =
                "UPDATE drafts SET future_improvements = json_set(future_improvements, ?1, ?2)
                       WHERE id = ?3 AND json_extract(future_improvements, ?1) = ?4";
            conn.execute(sql, params![path, text, draft_id, original])
                .map(|rows| rows == 1)
        })
        .await
    }

    pub async fn toggle_limitation(&self, draft_id: i64) -> Result<Option<bool>, Error> {
        self.call(move |conn| {
            let sql = "UPDATE drafts SET limitation_included = 1 - limitation_included
                       WHERE id = ?1 AND limitation IS NOT NULL";
            if conn.execute(sql, [draft_id])? == 0 {
                return Ok(None);
            }
            let sql = "SELECT limitation_included FROM drafts WHERE id = ?1";
            let flag: i64 = conn.query_row(sql, [draft_id], |row| row.get(0))?;
            Ok(Some(flag == 1))
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use crate::paths::Paths;

    #[tokio::test]
    async fn other_names_are_database_errors() {
        let tmp = tempfile::TempDir::new().unwrap();
        let paths = Paths::new(tmp.path().join("state"), tmp.path().join("cache"));
        let store = super::Store::open(&paths).await.unwrap();
        let error = store.set_decision("missing", "keptish").await.unwrap_err();
        assert!(error.to_string().starts_with("database:"), "{error}");
    }
}
