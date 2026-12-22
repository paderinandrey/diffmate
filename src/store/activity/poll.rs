use crate::error::Error;
use crate::store::Store;
use rusqlite::{Transaction, params};

pub(crate) fn success(tx: &Transaction<'_>, at: i64, requests: usize) -> rusqlite::Result<()> {
    tx.execute(
        "UPDATE poll_health SET success_at=?1, requests=?2, error_at=NULL, error=NULL WHERE id=1",
        params![at, i64::try_from(requests).unwrap_or(i64::MAX)],
    )
    .map(drop)
}

pub(crate) fn request(
    tx: &Transaction<'_>,
    target: i64,
    at: i64,
    draft: bool,
    own: bool,
) -> rusqlite::Result<()> {
    let kind = match (own, draft) {
        (false, false) => "requested",
        (false, true) => "draft_request",
        (true, false) => "own",
        (true, true) => "own_draft",
    };
    tx.execute(
        "INSERT INTO activity(at,target_id,kind) VALUES(?1,?2,?3)",
        params![at, target, kind],
    )
    .map(drop)
}

fn reason(error: &Error) -> &'static str {
    match error {
        Error::Command { args, detail, .. } if detail.starts_with("timed out") => {
            match args.as_str() {
                "pr view" => "GitHub PR lookup timed out",
                "api user" => "GitHub account lookup timed out",
                "own PR search" => "GitHub own PR search timed out",
                _ => "GitHub search timed out",
            }
        }
        Error::Command { detail, .. }
            if detail.contains("401") || detail.contains("not logged") =>
        {
            "Check GitHub authentication"
        }
        Error::Command { detail, .. } if detail.contains("rate limit") => "GitHub rate limit",
        Error::Db(_) | Error::Join(_) => "Could not update the local queue",
        Error::Json(_) => "Invalid GitHub response",
        _ => "GitHub search failed",
    }
}

impl Store {
    pub(crate) async fn record_poll_error(&self, error: &Error, at: i64) -> Result<(), Error> {
        let reason = reason(error);
        self.call(move |conn| {
            conn.execute(
                "UPDATE poll_health SET error_at=?1, error=?2 WHERE id=1",
                params![at, reason],
            )
            .map(drop)
        })
        .await
    }
}
