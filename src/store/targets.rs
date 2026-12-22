use super::{Store, TargetId, now_ms};
use crate::error::Error;
use crate::pr_url::PrRef;
use rusqlite::{Connection, params};

pub(super) fn clear_ref_cleanup(conn: &Connection, target: TargetId) -> rusqlite::Result<()> {
    conn.execute(
        "DELETE FROM pending_ref_cleanup WHERE target_id = ?1",
        [target],
    )
    .map(drop)
}

pub(super) fn record_observed_head(
    db: &Connection,
    target: TargetId,
    head: &str,
    started: i64,
    checked: i64,
) -> rusqlite::Result<bool> {
    db.execute(
        "UPDATE targets SET head_sha = ?1, head_checked_at = ?2
         WHERE id = ?3 AND (head_checked_at IS NULL OR head_checked_at <= ?4)",
        params![head, checked, target, started],
    )
    .map(|count| count == 1)
}

impl Store {
    pub async fn clear_ref_cleanup(&self, target: TargetId) -> Result<(), Error> {
        self.call(move |conn| clear_ref_cleanup(conn, target)).await
    }

    pub async fn pending_ref_cleanup(&self) -> Result<Vec<(TargetId, PrRef)>, Error> {
        self.call(|conn| {
            let mut stmt = conn.prepare(
                "SELECT t.id, t.owner, t.repo, t.number FROM pending_ref_cleanup p
                 JOIN targets t ON t.id = p.target_id ORDER BY t.id",
            )?;
            stmt.query_map([], |row| {
                let number: i64 = row.get(3)?;
                Ok((
                    row.get(0)?,
                    PrRef {
                        owner: row.get(1)?,
                        repo: row.get(2)?,
                        number: u64::try_from(number)
                            .map_err(|_| rusqlite::Error::IntegralValueOutOfRange(3, number))?,
                    },
                ))
            })?
            .collect()
        })
        .await
    }

    pub async fn observe_discussion_head(
        &self,
        target: TargetId,
        head: String,
        started: i64,
    ) -> Result<bool, Error> {
        self.call(move |conn| record_observed_head(conn, target, &head, started, now_ms()))
            .await
    }

    pub async fn set_known_head(&self, target: TargetId, head: &str) -> Result<(), Error> {
        let head = head.to_string();
        self.call(move |conn| {
            conn.execute(
                "UPDATE targets SET head_sha = ?1, head_checked_at = ?2 WHERE id = ?3",
                params![head, now_ms(), target],
            )
            .map(drop)
        })
        .await
    }
}
#[cfg(test)]
mod tests {
    use crate::{
        app::ProcessInfo,
        paths::Paths,
        pr_url::PrRef,
        store::{
            Store,
            poll::{Absent, Observation, SeenRequest},
        },
    };

    #[tokio::test]
    async fn stale_poll_cannot_regress_a_newer_head_or_retarget_the_queue() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::from_home(dir.path());
        let store = Store::open(&paths).await.unwrap();
        let process = ProcessInfo {
            pid: 1,
            started_at_ms: 0,
        };
        let pr = PrRef {
            owner: "o".into(),
            repo: "r".into(),
            number: 1,
        };
        let seen = |started, sha: &str| {
            vec![Observation::new(
                started,
                SeenRequest {
                    own_author: None,
                    pr: pr.clone(),
                    is_draft: false,
                    head_sha: Some(sha.into()),
                },
            )]
        };
        store
            .apply_observations(seen(1, "base"), vec![], 2, 100, &process)
            .await
            .unwrap();
        assert!(
            store
                .observe_discussion_head(1, "fresh".into(), 3)
                .await
                .unwrap()
        );
        let time = store
            .call(|db| {
                db.query_row("SELECT head_checked_at FROM targets", [], |row| {
                    row.get::<_, i64>(0)
                })
            })
            .await
            .unwrap();
        let absent = vec![Observation::new(
            3,
            (
                pr.clone(),
                Absent::Open {
                    head_sha: Some("old".into()),
                    is_draft: false,
                },
            ),
        )];
        for (hits, missing) in [(seen(3, "old"), vec![]), (vec![], absent)] {
            store
                .apply_observations(hits, missing, time + 1, 100, &process)
                .await
                .unwrap();
            let sql = "SELECT head_sha='fresh' AND head_checked_at=?1 AND queued_head='fresh' FROM targets";
            let fresh: bool = store
                .call(move |db| db.query_row(sql, [time], |r| r.get(0)))
                .await
                .unwrap();
            assert!(fresh);
        }
        store
            .apply_observations(seen(time + 2, "next"), vec![], time + 5, 100, &process)
            .await
            .unwrap();
        let sql = "SELECT next_attempt_at FROM jobs WHERE state='queued'";
        let due: i64 = store
            .call(move |db| db.query_row(sql, [], |r| r.get(0)))
            .await
            .unwrap();
        assert_eq!(due, time + 105);
    }
    #[tokio::test]
    async fn one_poll_can_include_reads_on_both_sides_of_a_refresh() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&Paths::from_home(dir.path())).await.unwrap();
        let process = ProcessInfo {
            pid: 1,
            started_at_ms: 0,
        };
        let pr = |number| PrRef {
            owner: "owner".into(),
            repo: "repo".into(),
            number,
        };
        let hit = |number, started, sha: &str| {
            Observation::new(
                started,
                SeenRequest {
                    own_author: None,
                    pr: pr(number),
                    is_draft: false,
                    head_sha: Some(sha.into()),
                },
            )
        };
        store
            .apply_observations(
                vec![hit(1, 1, "refresh"), hit(2, 1, "refresh")],
                vec![],
                20,
                100,
                &process,
            )
            .await
            .unwrap();
        let missing = Observation::new(
            21,
            (
                pr(2),
                Absent::Open {
                    head_sha: Some("new".into()),
                    is_draft: false,
                },
            ),
        );
        store
            .apply_observations(vec![hit(1, 19, "old")], vec![missing], 30, 100, &process)
            .await
            .unwrap();
        let heads = store
            .call(|db| {
                let mut query = db.prepare(
                    "SELECT head_sha,head_checked_at,queued_head FROM targets ORDER BY number",
                )?;
                query
                    .query_map([], |r| {
                        Ok((
                            r.get::<_, String>(0)?,
                            r.get::<_, i64>(1)?,
                            r.get::<_, String>(2)?,
                        ))
                    })?
                    .collect::<rusqlite::Result<Vec<_>>>()
            })
            .await
            .unwrap();
        assert_eq!(
            heads,
            [
                ("refresh".into(), 20, "refresh".into()),
                ("new".into(), 30, "new".into())
            ]
        );
    }
}
