use super::support::{captured, failure, finding, output, schemas};
use super::{AgentOutcome, GrokOutput, classify_for};
use serde_json::{Value, json};

fn cursor(body: &str, code: i32) -> AgentOutcome {
    classify_for(&captured(body, code), &schemas(), GrokOutput::Cursor)
}

fn result(text: &str) -> Value {
    json!({"type":"result","subtype":"success","is_error":false,"result":text})
}

#[test]
fn uses_only_the_last_result_string() {
    let clean = output("no_findings", &[]).to_string();
    let review = output("findings", &[finding()]);
    let mut last = result(&format!("  {review}\n"));
    last["duration_ms"] = json!(23);
    last["total_cost_usd"] = json!(0.0);
    let stream = format!(
        "{}\n{}\n{}\n",
        result(&clean),
        json!({"type":"assistant","text":"ignored"}),
        last
    );
    let AgentOutcome::Succeeded { raw, metrics, .. } = cursor(&stream, 0) else {
        panic!("expected a valid review")
    };
    assert_eq!(raw, review);
    assert_eq!(metrics.duration_ms, Some(23));
    assert_eq!(metrics.total_cost_usd, Some(0.0));
    let bad = format!("{stream}{}", result("bad"));
    assert_eq!(failure(cursor(&bad, 0)).0, "invalid_output");
}

#[test]
fn never_extracts_json_from_other_fields_or_partial_output() {
    let clean = output("no_findings", &[]);
    let value = result(&clean.to_string());
    for candidate in [
        json!({"type":"assistant","subtype":"success","is_error":false,"result":clean.to_string()}),
        json!({"type":"result","subtype":"success","is_error":false,"structured_output":clean}),
        json!({"type":"result","subtype":"success","is_error":false,"result":clean}),
        json!({"type":"result","subtype":"success","result":clean.to_string()}),
    ] {
        assert_eq!(
            failure(cursor(&candidate.to_string(), 0)).0,
            "invalid_output"
        );
    }
    assert_eq!(failure(cursor(&value.to_string(), 1)).0, "agent_error");
    let mut bad = value;
    bad["is_error"] = json!(true);
    assert_eq!(failure(cursor(&bad.to_string(), 0)).0, "agent_error");
}

#[test]
fn rejects_prose_multiple_documents_and_schema_violations() {
    let clean = output("no_findings", &[]);
    let mut bad = clean.clone();
    bad["extra"] = json!("untrusted");
    let mut bad_line = finding();
    bad_line["line"] = json!(0);
    for text in [
        format!("Here is my review: {clean}"),
        format!("{clean}\n{clean}"),
        format!("{clean} text"),
        format!("```json\n{clean}\n```"),
        json!(clean.to_string()).to_string(),
        String::new(),
        bad.to_string(),
        output("no_findings", &[finding()]).to_string(),
        output("findings", &[bad_line]).to_string(),
        clean
            .to_string()
            .replacen('{', "{\"status\":\"findings\",", 1),
    ] {
        assert_eq!(
            failure(cursor(&result(&text).to_string(), 0)).0,
            "invalid_output",
            "{text}"
        );
    }
}

#[test]
fn cursor_errors_locate_problems_without_echoing_model_content() {
    let clean = output("no_findings", &[]);
    let mut missing = clean.clone();
    missing.as_object_mut().unwrap().remove("limitation");
    let duplicate = clean
        .to_string()
        .replacen('{', "{\"limitation\":\"private\",", 1);
    let mut extra = clean.clone();
    extra["private"] = json!(true);
    for (text, cause) in [
        (format!("{clean}\nprivate"), "line 2, column"),
        (duplicate, "line 1, column"),
        (missing.to_string(), "missing \"limitation\""),
        (extra.to_string(), "/additionalProperties"),
    ] {
        let (_, detail, _) = failure(cursor(&result(&text).to_string(), 0));
        assert!(detail.message.contains(cause), "{}", detail.message);
        assert!(!detail.message.contains("private"));
    }
}

proptest::proptest! {
    #[test]
    fn text_outside_the_document_is_never_accepted(extra in "[a-zA-Z]{1,16}") {
        let clean=output("no_findings",&[]).to_string();
        for mixed in [format!("{extra}{clean}"),format!("{clean}{extra}")] {
            proptest::prop_assert_eq!(failure(cursor(&result(&mixed).to_string(),0)).0,"invalid_output");
        }
    }
}
