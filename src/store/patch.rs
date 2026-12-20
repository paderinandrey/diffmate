use super::{Store, records::Threads};
use crate::{error::Error, pr_url::PrRef};
use rusqlite::OptionalExtension;

pub(crate) struct Patch {
    pub bytes: Vec<u8>,
    pub head: String,
    pub base: String,
    pub pr: PrRef,
    pub threads: Option<Threads>,
}

impl Store {
    pub async fn patch(&self, draft: i64) -> Result<Option<Patch>, Error> {
        self.call(move |conn| {
            let sql = "SELECT d.review_patch, r.head_sha, r.merge_base_sha,
                       t.owner,t.repo,t.number,d.review_threads
                       FROM drafts d JOIN runs r ON r.id=d.run_id
                       JOIN targets t ON t.id=r.target_id
                       WHERE d.id=?1 AND d.review_patch IS NOT NULL AND r.state='succeeded'";
            conn.query_row(sql, [draft], |row| {
                let raw: Option<String> = row.get(6)?;
                let threads = raw
                    .as_deref()
                    .map(serde_json::from_str)
                    .transpose()
                    .map_err(|err| {
                        rusqlite::Error::FromSqlConversionFailure(
                            6,
                            rusqlite::types::Type::Text,
                            Box::new(err),
                        )
                    })?;
                let number: i64 = row.get(5)?;
                Ok(Patch {
                    bytes: row.get(0)?,
                    head: row.get(1)?,
                    base: row.get(2)?,
                    pr: PrRef {
                        owner: row.get(3)?,
                        repo: row.get(4)?,
                        number: u64::try_from(number)
                            .map_err(|_| rusqlite::Error::IntegralValueOutOfRange(5, number))?,
                    },
                    threads,
                })
            })
            .optional()
        })
        .await
    }
}
