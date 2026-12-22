pub(crate) mod poll;
mod row;
#[cfg(test)]
mod tests;

use super::Store;
use crate::error::Error;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Kind {
    Requested,
    Own,
    Queued,
    Held,
    Preparing,
    Started,
    Ready,
    Reused,
    Retry,
    Failed,
    Cancelled,
}

#[derive(Debug)]
pub(crate) struct Event {
    pub id: i64,
    pub at: i64,
    pub label: String,
    pub kind: Kind,
    pub origin: Option<String>,
    pub reviewer: Option<String>,
    pub detail: String,
}

#[derive(Debug, Default)]
pub(crate) struct Snapshot {
    pub success: Option<(i64, i64)>,
    pub error: Option<(i64, String)>,
    pub events: Vec<Event>,
}

impl Store {
    pub async fn activity(&self) -> Result<Snapshot, Error> {
        self.call(|conn| {
            let tx = conn.transaction()?;
            let events = tx
                .prepare_cached(include_str!("activity/events.sql"))?
                .query_map([], row::event)?
                .collect::<rusqlite::Result<_>>()?;
            let mut view = Snapshot {
                events,
                ..Snapshot::default()
            };
            tx.query_row(
                "SELECT success_at, requests, error_at, error FROM poll_health WHERE id=1",
                [],
                |row| {
                    if let Some(at) = row.get(0)? {
                        view.success = Some((at, row.get(1)?));
                    }
                    if let Some(at) = row.get(2)? {
                        view.error = Some((at, row.get(3)?));
                    }
                    Ok(())
                },
            )?;
            tx.commit()?;
            Ok(view)
        })
        .await
    }
}
