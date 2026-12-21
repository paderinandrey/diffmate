mod queue;

use super::Store;
use crate::{
    error::Error,
    gh::{Action, Thread},
};
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub(crate) struct Request {
    pub login: String,
    pub thread: Thread,
    pub action: Action,
}

pub(crate) struct Work {
    pub id: i64,
    pub draft: i64,
    pub request: Request,
}

pub(crate) struct Report {
    pub id: i64,
    pub state: String,
    pub message: String,
}

impl Store {
    pub async fn thread_work(&self) -> Result<bool, Error> {
        self.call(|db| db.query_row("SELECT EXISTS(SELECT 1 FROM thread_actions WHERE state IN ('queued','checking','sending'))",[],|r|r.get(0))).await
    }

    pub async fn thread_report(&self, draft: i64) -> Result<Option<Report>, Error> {
        self.call(move|db| db.query_row("SELECT id,state,message FROM thread_actions WHERE draft_id=?1 ORDER BY id DESC LIMIT 1",[draft],|r|Ok(Report{id:r.get(0)?,state:r.get(1)?,message:r.get(2)?})).optional()).await
    }

    pub async fn change_action(
        &self,
        id: i64,
        from: &'static str,
        state: &'static str,
        message: String,
    ) -> Result<(), Error> {
        self.call(move |db| {
            let changed = db.execute(
                "UPDATE thread_actions SET state=?1,message=?2 WHERE id=?3 AND state=?4",
                params![state, message, id, from],
            )?;
            if changed != 1 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            Ok(())
        })
        .await
    }
}

pub(super) fn recover(db: &rusqlite::Connection) -> rusqlite::Result<()> {
    db.execute("UPDATE thread_actions SET state='failed',message='Checks interrupted. Nothing sent.' WHERE state='checking'",[])?;
    db.execute("UPDATE thread_actions SET state='unknown',message='Thread update interrupted. Check GitHub before retrying.' WHERE state='sending'",[])?;
    Ok(())
}
