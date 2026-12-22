use super::{Event, Kind};
use rusqlite::{Result, Row};

fn failure(row: &Row<'_>) -> Result<&'static str> {
    match row.get::<_, Option<String>>("problem")?.as_deref() {
        Some("policy") => return Ok("Codex needs repository permission and a model"),
        Some("github") => return Ok("GitHub request failed"),
        Some("git") => return Ok("Git operation failed"),
        Some("rate_limit") => return Ok("Reviewer rate limit"),
        Some("auth") => return Ok("Reviewer authentication or access denied"),
        Some("server") => return Ok("Reviewer service unavailable"),
        Some("schema") => return Ok("Cursor rejected the native Grok schema"),
        _ => {}
    }
    let cause: Option<String> = row.get("interrupted_cause")?;
    let kind: Option<String> = row.get("failure_kind")?;
    Ok(match (kind.as_deref(), cause.as_deref()) {
        (Some("timeout"), _) => "Review timed out",
        (Some("agent_error"), _) => "Agent reported an error",
        (Some("cli_error"), _) => "CLI or preparation error",
        (Some("invalid_output"), _) => "Invalid review output",
        (_, Some("crash")) => "Runner crashed",
        (_, Some("shutdown")) => "Runner stopped",
        (_, Some("user_cancel")) => "Cancelled by user",
        (Some("interrupted"), _) => "Review interrupted",
        _ => "Could not prepare review",
    })
}

fn details(row: &Row<'_>) -> Result<(Kind, String)> {
    let time = |at| crate::watch::utc(at).replace('T', " ");
    let at = row.get::<_, Option<i64>>("due")?.map(time);
    let kind: String = row.get("kind")?;
    if let Some(read) = crate::gh::transient::ReadFailure::from_code(&kind) {
        return Ok(match at {
            Some(due) => (Kind::Retry, format!("{}, retry at {due}", read.message)),
            None => (Kind::Failed, read.message.into()),
        });
    }
    Ok(match kind.as_str() {
        "own" => (Kind::Own, "Own pull request".into()),
        "own_draft" => (Kind::Own, "Own draft, waiting for ready".into()),
        "requested" => (Kind::Requested, "Direct review request".into()),
        "draft_request" => (Kind::Requested, "Draft PR, waiting for ready".into()),
        "queued" => (
            Kind::Queued,
            at.map_or_else(String::new, |t| format!("Scheduled for {t}")),
        ),
        "held" => (Kind::Held, "Waiting for the draft PR to be ready".into()),
        "preparing" => (Kind::Preparing, "Resolving revision".into()),
        "started" => (Kind::Started, String::new()),
        "ready" | "reused" => {
            let count: i64 = row.get("findings")?;
            let label = if count == 1 { "finding" } else { "findings" };
            let action = if kind == "ready" {
                Kind::Ready
            } else {
                Kind::Reused
            };
            let empty = row
                .get::<_, Option<bool>>("empty_diff")?
                .unwrap_or_default();
            let note = if empty { ", empty diff" } else { "" };
            (action, format!("{count} {label}{note}"))
        }
        "retry" => {
            let reason = failure(row)?;
            let info = at.map_or_else(|| reason.to_owned(), |t| format!("{reason}, retry at {t}"));
            (Kind::Retry, info)
        }
        "cancelled" => (Kind::Cancelled, String::new()),
        _ => (Kind::Failed, failure(row)?.into()),
    })
}

pub(super) fn event(row: &Row<'_>) -> Result<Event> {
    let (kind, detail) = details(row)?;
    let mut origin: Option<String> = row.get("origin")?;
    let reviewer = if let Some(provider) = row.get::<_, Option<String>>("reviewer")? {
        let model: String = row.get("reviewer_model")?;
        let reason: String = row.get("reviewer_reason")?;
        let name = if provider == "codex" {
            format!("Codex ({model})")
        } else {
            "Grok".into()
        };
        if origin.as_deref() == Some(&reason) {
            origin = None;
        }
        Some(format!("{name} / {reason}"))
    } else {
        None
    };
    Ok(Event {
        id: row.get("id")?,
        at: row.get("at")?,
        label: row.get("label")?,
        kind,
        origin,
        reviewer,
        detail,
    })
}
