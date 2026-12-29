use super::{RunId, Store};
use crate::error::Error;
use rusqlite::{Connection, OptionalExtension, params};
use std::collections::HashSet;

fn marked(db: &Connection, draft: i64) -> rusqlite::Result<HashSet<usize>> {
    db.prepare("SELECT file_index FROM viewed_files WHERE draft_id=?1")?
        .query_map([draft], |r| {
            let value: i64 = r.get(0)?;
            usize::try_from(value).map_err(|_| rusqlite::Error::IntegralValueOutOfRange(0, value))
        })?
        .collect()
}

fn file_index(index: usize) -> rusqlite::Result<i64> {
    i64::try_from(index).map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))
}

impl Store {
    pub async fn viewed(&self, draft: i64) -> Result<HashSet<usize>, Error> {
        self.call(move |db| marked(db, draft)).await
    }

    pub async fn set_viewed(&self, draft: i64, file: usize, viewed: bool) -> Result<(), Error> {
        self.call(move |db| {
            let sql = if viewed {
                "INSERT INTO viewed_files (draft_id,file_index) VALUES (?1,?2) ON CONFLICT DO NOTHING"
            } else {
                "DELETE FROM viewed_files WHERE draft_id=?1 AND file_index=?2"
            };
            db.execute(sql, params![draft, file_index(file)?]).map(drop)
        })
        .await
    }
}

fn sections(patch: &[u8]) -> impl Iterator<Item = &[u8]> {
    let mut rest = patch;
    let mut start = None;
    let truncated = patch.starts_with(b"TRUNCATED:");
    std::iter::from_fn(move || {
        while !rest.is_empty() {
            let here = rest;
            let end = rest
                .iter()
                .position(|&b| b == b'\n')
                .map_or(rest.len(), |i| i + 1);
            rest = &rest[end..];
            if here.starts_with(b"diff --git ")
                && let Some(previous) = start.replace(here)
            {
                return Some(&previous[..previous.len() - here.len()]);
            }
        }
        start.take().filter(|_| !truncated)
    })
}

pub(super) fn inherit(
    db: &Connection,
    run: RunId,
    draft: i64,
    patch: &[u8],
) -> rusqlite::Result<()> {
    let Some(previous) = db
        .query_row(
            "SELECT d.id FROM drafts d JOIN runs r ON r.id=d.run_id
         WHERE r.target_id=(SELECT target_id FROM runs WHERE id=?1)
           AND r.state='succeeded' AND r.id < ?1 ORDER BY r.id DESC LIMIT 1",
            [run],
            |row| row.get::<_, i64>(0),
        )
        .optional()?
    else {
        return Ok(());
    };
    let viewed = marked(db, previous)?;
    if viewed.is_empty() {
        return Ok(());
    }
    let old: Vec<u8> = db.query_row(
        "SELECT review_patch FROM drafts WHERE id=?1",
        [previous],
        |r| r.get(0),
    )?;
    let unchanged: HashSet<_> = sections(&old)
        .enumerate()
        .filter_map(|(i, bytes)| viewed.contains(&i).then_some(bytes))
        .collect();
    let mut insert = db.prepare("INSERT INTO viewed_files (draft_id,file_index) VALUES (?1,?2)")?;
    for (index, bytes) in sections(patch).enumerate() {
        if unchanged.contains(bytes) {
            insert.execute(params![draft, file_index(index)?])?;
        }
    }
    Ok(())
}
