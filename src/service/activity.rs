use crate::error::Error;
use crate::paths::Paths;
use crate::render::sanitize;
use crate::store::Store;
use crate::watch::utc;

pub(super) async fn report(paths: &Paths) -> Result<String, Error> {
    let Some(store) = Store::open_read_only(paths).await? else {
        return Ok(format_activity(None, ""));
    };
    store
        .call(|conn| {
            conn.query_row(
                "SELECT success_at, requests,
                    (SELECT coalesce(group_concat('#' || j.id || ' ' || j.kind || ' ' ||
                              t.owner || '/' || t.repo || '#' || t.number, ', ' ORDER BY j.id), '')
                     FROM jobs j JOIN targets t ON t.id=j.target_id WHERE j.state='running')
                 FROM poll_health WHERE id=1",
                [],
                |row| {
                    let last: Option<i64> = row.get(0)?;
                    let count = row.get(1)?;
                    let poll = last.map(|at| (at, count));
                    Ok(format_activity(poll, row.get_ref(2)?.as_str()?))
                },
            )
        })
        .await
}

fn format_activity(poll: Option<(i64, i64)>, jobs: &str) -> String {
    let poll = poll.map_or_else(
        || "none recorded".into(),
        |(at, count)| format!("{} (direct requests: {count})", utc(at)),
    );
    let jobs = if jobs.is_empty() { "none" } else { jobs };
    let jobs = sanitize(jobs).replace(['\n', '\t'], " ");
    format!("last successful GitHub poll: {poll}\nrunning jobs: {jobs}")
}
