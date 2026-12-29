use super::final_message;
use crate::agent::{codex::input::SCHEMA, envelope, schema::Schemas};
use serde_json::{Value, json};

#[test]
fn rejects_partial_multiple_errored_or_tool_events() {
    let start = json!({"type":"turn.started"});
    let answer = json!({"type":"item.completed","item":{"type":"agent_message","phase":"final_answer","text":"ok"}});
    let done = json!({"type":"turn.completed"});
    let ok = format!("{start}\n{answer}\n{done}");
    assert_eq!(final_message(ok.as_bytes()), Ok("ok".into()));
    for text in [
        format!("{answer}\n{done}"),
        format!("{start}\n{answer}"),
        format!("{ok}\ngarbage"),
        format!("{start}\n{answer}\n{answer}\n{done}"),
        ok.replace("final_answer", "commentary"),
        ok.replace("turn.completed", "turn.failed"),
        ok.replace("agent_message", "command_execution"),
        ok.replace("agent_message", "mcp_tool_call"),
    ] {
        assert!(final_message(text.as_bytes()).is_err());
    }
}

#[test]
fn wire_schema_requires_all_keys_and_local_validator_still_checks_anchors() {
    let schema: Value = serde_json::from_str(SCHEMA).unwrap();
    let validator = jsonschema::draft202012::new(&schema).unwrap();
    let local = Schemas::load().unwrap();
    for obj in [&schema, &schema["$defs"]["finding"]] {
        assert_eq!(obj["additionalProperties"], false);
        for key in obj["properties"].as_object().unwrap().keys() {
            assert!(obj["required"].as_array().unwrap().iter().any(|k| k == key));
        }
    }
    let mut body = json!({"status":"findings","limitation":null,"findings":[{
        "severity":"low","line":2,"path":"a","side":"RIGHT",
        "title":"Title","body":"Explain","previous_finding_id":null
    }],"fixed_findings":[{"previous_finding_id":"1.1","evidence":"The new guard handles empty input."}],
       "future_improvements":[]});
    assert!(validator.is_valid(&body));
    assert!(envelope::document(&body.to_string(), &local, "Codex").is_ok());
    body["findings"][0]["side"] = Value::Null;
    assert!(validator.is_valid(&body));
    assert!(envelope::document(&body.to_string(), &local, "Codex").is_err());
}
