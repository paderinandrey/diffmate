use crate::agent::{AgentOutcome, FailureKind, envelope, schema::Schemas};
use crate::proc::Captured;
use crate::store::records::Metrics;
use serde_json::Value;

#[cfg(test)]
mod tests;

fn final_message(stdout: &[u8]) -> Result<String, &'static str> {
    let (mut started, mut done, mut result) = (false, false, None);
    for line in stdout
        .split(|v| *v == b'\n')
        .map(<[u8]>::trim_ascii)
        .filter(|v| !v.is_empty())
    {
        let event: Value = serde_json::from_slice(line).map_err(|_| "invalid Codex JSON event")?;
        if done {
            return Err("unexpected data after Codex turn");
        }
        match event["type"].as_str() {
            Some("thread.started") if !started => {}
            Some("turn.started") if !started => started = true,
            Some("item.completed")
                if event["item"]["type"] == "error" && event["item"]["severity"] == "warning" => {}
            Some("item.completed") if started && event["item"]["type"] == "agent_message" => {
                match event["item"]["phase"].as_str() {
                    Some("commentary") if result.is_none() => {}
                    Some("final_answer") if result.is_none() => {
                        let text = event["item"]["text"]
                            .as_str()
                            .ok_or("missing Codex output")?;
                        result = Some(text.to_owned());
                    }
                    _ => return Err("ambiguous Codex output"),
                }
            }
            Some("item.completed") if started && event["item"]["type"] == "reasoning" => {}
            Some("turn.completed") if started => done = true,
            _ => return Err("unexpected Codex event or tool use"),
        }
    }
    result
        .filter(|_| done)
        .ok_or("Codex did not complete a review")
}

pub(super) fn classify(captured: &Captured, schemas: &Schemas, metrics: Metrics) -> AgentOutcome {
    let code = captured.status.code();
    if !captured.status.success() {
        return super::failed(
            FailureKind::AgentError,
            format!("Codex review failed (exit {code:?})"),
            code,
            metrics,
        );
    }
    let text = if captured.stdout_overflow {
        Err("Codex output exceeds capture limit")
    } else {
        final_message(&captured.stdout)
    };
    let parsed = text
        .map_err(String::from)
        .and_then(|text| envelope::document(&text, schemas, "Codex"));
    match parsed {
        Ok((output, raw)) => AgentOutcome::Succeeded {
            output,
            raw,
            metrics,
        },
        Err(message) => super::failed(FailureKind::InvalidOutput, message, code, metrics),
    }
}
