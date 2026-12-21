use super::{Request, Store, Work};
use crate::{
    error::Error,
    store::{now_ms, status::draft_run},
};
use rusqlite::{OptionalExtension, params};

impl Store {
    pub async fn queue_thread_action(
        &self,
        draft: i64,
        request: Request,
    ) -> Result<Option<i64>, Error> {
        let Some(thread) = request.thread.id.clone().filter(|s| !s.is_empty()) else {
            return Ok(None);
        };
        let message = format!("{} queued. Waiting for runner.", request.action.label());
        let json = serde_json::to_string(&request)?;
        self.call(move |db| {
            let sql = format!(
                "INSERT INTO thread_actions(draft_id,thread_id,request,state,message,created_at)
                SELECT d.id,?2,?3,'queued',?4,?5 FROM drafts d
                JOIN runs r ON d.run_id=r.id JOIN targets t ON t.id=r.target_id
                WHERE d.id=?1 AND r.id={} AND r.head_sha=t.head_sha
                AND d.review_patch IS NOT NULL
                ON CONFLICT DO NOTHING RETURNING id",
                draft_run()
            );
            db.query_row(
                &sql,
                params![draft, thread, json, message, now_ms()],
                |row| row.get(0),
            )
            .optional()
        })
        .await
    }

    pub async fn claim_thread_action(&self) -> Result<Option<Work>, Error> {
        self.call(|db| {
            db.query_row(
                "UPDATE thread_actions SET state='checking',message='Checking GitHub thread...'
               WHERE id=(SELECT id FROM thread_actions WHERE state='queued' ORDER BY id LIMIT 1)
               AND state='queued' RETURNING id,draft_id,request",
                [],
                |row| {
                    let text: String = row.get(2)?;
                    let request = serde_json::from_str(&text).map_err(|e| {
                        rusqlite::Error::FromSqlConversionFailure(
                            2,
                            rusqlite::types::Type::Text,
                            Box::new(e),
                        )
                    })?;
                    Ok(Work {
                        id: row.get(0)?,
                        draft: row.get(1)?,
                        request,
                    })
                },
            )
            .optional()
        })
        .await
    }

    pub async fn begin_thread_send(&self, id: i64) -> Result<bool, Error> {
        self.call(move|db|{
            let sql=format!("UPDATE thread_actions SET state='sending',message='Sending thread update...'
               WHERE id=?1 AND state='checking' AND EXISTS(
               SELECT 1 FROM drafts d JOIN runs r ON r.id=d.run_id JOIN targets t ON r.target_id=t.id
               WHERE d.id=thread_actions.draft_id AND r.id={} AND t.head_sha=r.head_sha)",draft_run());
            Ok(db.execute(&sql,[id])?==1)
        }).await
    }
}
