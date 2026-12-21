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

pub(crate) struct Receipt {
    pub report: Report,
    pub draft: i64,
    pub thread: String,
    pub action: String,
    pub login: String,
    pub path: String,
    pub created: i64,
}

impl Store {
    pub async fn thread_history(&self, target: super::TargetId) -> Result<Vec<Receipt>, Error> {
        self.call(move |db| {
            let mut query = db.prepare(
                "SELECT a.id,a.state,a.message,a.draft_id,a.thread_id,
                    CASE WHEN json_type(a.request,'$.action')='object' THEN 'Reply'
                         ELSE json_extract(a.request,'$.action') END,
                    json_extract(a.request,'$.login'),
                    COALESCE(json_extract(a.request,'$.thread.path'),'no path'),a.created_at
                 FROM thread_actions a JOIN drafts d ON d.id=a.draft_id
                 JOIN runs r ON r.id=d.run_id WHERE r.target_id=?1 ORDER BY a.id DESC",
            )?;
            query
                .query_map([target], |r| {
                    Ok(Receipt {
                        report: Report {
                            id: r.get(0)?,
                            state: r.get(1)?,
                            message: r.get(2)?,
                        },
                        draft: r.get(3)?,
                        thread: r.get(4)?,
                        action: r.get(5)?,
                        login: r.get(6)?,
                        path: r.get(7)?,
                        created: r.get(8)?,
                    })
                })?
                .collect()
        })
        .await
    }

    pub async fn thread_work(&self) -> Result<bool, Error> {
        self.call(|db| db.query_row("SELECT EXISTS(SELECT 1 FROM thread_actions WHERE state IN ('queued','checking','sending'))",[],|r|r.get(0))).await
    }

    pub async fn thread_report(
        &self,
        draft: i64,
        id: Option<i64>,
    ) -> Result<Option<Report>, Error> {
        self.call(move |db| {
            db.query_row(
                "SELECT id,state,message FROM thread_actions WHERE draft_id=?1
                AND (?2 IS NULL OR id=?2) ORDER BY id DESC LIMIT 1",
                params![draft, id],
                |r| {
                    Ok(Report {
                        id: r.get(0)?,
                        state: r.get(1)?,
                        message: r.get(2)?,
                    })
                },
            )
            .optional()
        })
        .await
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
