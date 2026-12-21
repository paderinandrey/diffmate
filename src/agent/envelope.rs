#[cfg(test)]
mod cursor_tests;
mod fields;
#[cfg(test)]
mod golden_tests;
#[cfg(test)]
mod property_tests;
#[cfg(test)]
mod support;
#[cfg(test)]
mod synthetic_tests;
#[cfg(test)]
mod tests;

use super::schema::Schemas;
use super::{AgentOutcome, FailureDetail, FailureKind, ReviewOutput, ReviewStatus};
use crate::config::GrokOutput;
use crate::proc::{Captured, excerpt};
use crate::store::records::Metrics;
use fields::Fields;
use serde_json::Value;

const RETRIES_EXHAUSTED: &str = "error_max_structured_output_retries";

pub(crate) fn cursor_rejection(detail: &FailureDetail) -> bool {
    detail.subtype.as_deref() == Some("error_during_execution")
        && detail.is_error == Some(true)
        && detail
            .errors
            .as_ref()
            .and_then(|v| v.get(0))
            .and_then(Value::as_str)
            .is_some_and(|s| {
                s.starts_with(
                    "outputSchema (--json-schema) does not apply to Cursor-managed inference",
                )
            })
}

pub(crate) const CURSOR_REJECTION: &str = "Cursor-managed inference rejected --json-schema. Set grok_output = \"cursor\" in ~/.config/diffmate/config.toml and restart watch.";

fn failed(kind: FailureKind, detail: FailureDetail, metrics: Metrics) -> AgentOutcome {
    AgentOutcome::Failed {
        kind,
        detail,
        metrics,
    }
}

fn native(fields: &Fields) -> Result<Value, String> {
    let value = match fields.get("structured_output") {
        None | Some(Value::Null) => return Err("success envelope has no structured_output".into()),
        Some(Value::String(text)) => serde_json::from_str(text)
            .map_err(|error| format!("structured_output is a string that is not JSON: {error}"))?,
        Some(other) => other.clone(),
    };
    Ok(value)
}

fn structured(
    fields: &Fields,
    schemas: &Schemas,
    mode: GrokOutput,
) -> Result<(ReviewOutput, Value), String> {
    let (output, value) = match mode {
        GrokOutput::Native => {
            let value = native(fields)?;
            schemas
                .check(&value)
                .map_err(|why| format!("structured_output violates the schema: {why}"))?;
            let output = serde_json::from_value::<ReviewOutput>(value.clone())
                .map_err(|error| error.to_string())?;
            (output, value)
        }
        GrokOutput::Cursor => {
            if fields.get("type").and_then(Value::as_str) != Some("result") {
                return Err("Cursor response has no final result envelope".into());
            }
            let text = fields
                .get("result")
                .and_then(Value::as_str)
                .ok_or("Cursor result must be a JSON string")?;
            return document(text, schemas, "Cursor");
        }
    };
    consistent(output, value)
}

pub(super) fn document(
    text: &str,
    schemas: &Schemas,
    name: &str,
) -> Result<(ReviewOutput, Value), String> {
    let value: Value = serde_json::from_str(text).map_err(|error| {
        format!(
            "Invalid {name} JSON at line {}, column {} (expected one document)",
            error.line(),
            error.column()
        )
    })?;
    schemas
        .check_redacted(&value)
        .map_err(|path| format!("{name} result violates the review schema at {path}"))?;
    let output: ReviewOutput = serde_json::from_str(text).map_err(|error| {
        format!(
            "{name} result contains duplicate or invalid fields at line {}, column {}",
            error.line(),
            error.column()
        )
    })?;
    consistent(output, value)
}

fn consistent(output: ReviewOutput, value: Value) -> Result<(ReviewOutput, Value), String> {
    if (output.status == ReviewStatus::Findings) == output.findings.is_empty() {
        return Err("status disagrees with findings".into());
    }
    Ok((output, value))
}

#[cfg(test)]
fn classify(captured: &Captured, schemas: &Schemas) -> AgentOutcome {
    classify_for(captured, schemas, GrokOutput::Native)
}

pub(crate) fn classify_for(
    captured: &Captured,
    schemas: &Schemas,
    mode: GrokOutput,
) -> AgentOutcome {
    let exit_code = captured.status.code();
    let stderr = excerpt(&captured.stderr, 500);
    let mut detail = FailureDetail {
        exit_code,
        stderr_excerpt: Some(stderr).filter(|text| !text.is_empty()),
        ..FailureDetail::default()
    };
    let fields = (!captured.stdout_overflow).then_some(&captured.stdout);
    let fields = fields.and_then(|stdout| Fields::parse(stdout));
    let Some(fields) = fields else {
        let overflow = captured.stdout_overflow;
        detail.message = if overflow {
            "stdout exceeds the capture limit".into()
        } else {
            "stdout is not a result envelope".into()
        };
        return failed(FailureKind::InvalidOutput, detail, Metrics::default());
    };
    let metrics = fields.metrics();
    detail.subtype = fields.subtype().map(str::to_string);
    detail.is_error = fields.get("is_error").and_then(Value::as_bool);
    detail.errors = fields.get("errors").cloned();
    detail.api_error_status = fields.get("api_error_status").cloned();
    detail.terminal_reason = fields.get("terminal_reason").cloned();
    let subtype = fields.subtype().unwrap_or("none").to_string();
    if fields.logged_out() {
        detail.message = "Grok CLI is not authenticated".into();
        return failed(FailureKind::CliError, detail, metrics);
    }
    if cursor_rejection(&detail) {
        detail.message = CURSOR_REJECTION.into();
        return failed(FailureKind::AgentError, detail, metrics);
    }
    if fields.subtype() == Some(RETRIES_EXHAUSTED) {
        detail.message = "the agent could not produce schema-valid output".into();
        return failed(FailureKind::InvalidOutput, detail, metrics);
    }
    if exit_code != Some(0) || detail.is_error == Some(true) || fields.subtype() != Some("success")
    {
        let reason = fields.reason();
        detail.message = format!("agent run failed ({subtype}, exit {exit_code:?}): {reason}");
        return failed(FailureKind::AgentError, detail, metrics);
    }
    if detail.is_error.is_none() {
        detail.message = "success envelope has no boolean is_error".into();
        return failed(FailureKind::InvalidOutput, detail, metrics);
    }
    match structured(&fields, schemas, mode) {
        Ok((output, raw)) => AgentOutcome::Succeeded {
            output,
            raw,
            metrics,
        },
        Err(message) => {
            detail.message = message;
            failed(FailureKind::InvalidOutput, detail, metrics)
        }
    }
}
