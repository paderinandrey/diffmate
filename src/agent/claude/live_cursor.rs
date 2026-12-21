use super::ClaudeCli;
use crate::agent::{AgentOutcome, AgentRequest, envelope::classify_for, supervisor};
use crate::config::GrokOutput;
use crate::proc::Limits;
use crate::procenv::InheritedEnv;
use std::ffi::OsStr;
use std::time::Duration;

#[tokio::test]
#[ignore = "one model request with synthetic code; needs an authorized Cursor account"]
async fn live_cursor_synthetic_json() {
    let dir = tempfile::tempdir().unwrap();
    let env = InheritedEnv::capture().pick(&[
        "PATH", "HOME", "USER", "LOGNAME", "TMPDIR", "LANG", "LC_ALL", "LC_CTYPE",
    ]);
    let cli = ClaudeCli::new(&InheritedEnv::from_pairs(env))
        .unwrap()
        .with_output(GrokOutput::Cursor);
    let worktree = dir.path().to_path_buf();
    let request = AgentRequest::new(worktree.clone(), worktree.clone(), worktree.join("unused"));
    let rules = "Use only the invented example in the prompt. Never use tools or read files. Reply with exactly one JSON object. No Markdown, commentary or code fences.";
    let mut args = cli.args_for(&request, rules);
    let prompt = r#"Review this invented Python function from example.py line 1: def first_label(labels): return labels[len(labels)]
Return a single JSON object describing the indexing bug with this shape. Replace TITLE and BODY with one short English sentence each.
{"status":"findings","limitation":null,"findings":[{"severity":"high","path":"example.py","line":1,"side":"RIGHT","title":"TITLE","body":"BODY","previous_finding_id":null}],"future_improvements":[]}"#;
    args[1] = prompt.into();
    let deny = args.iter().position(|v| v == "--disallowed-tools").unwrap();
    args[deny + 1].push(",read_file,grep,list_dir");
    args.extend(["--max-turns".into(), "1".into()]);
    assert!(
        !args
            .iter()
            .any(|a| a == "--json-schema" || a.to_string_lossy().contains("$defs"))
    );
    let run = supervisor::capture(
        OsStr::new("grok"),
        &args,
        cli.env_vars(),
        Some(&request),
        true,
        Limits {
            stdout: 8 << 20,
            stderr: 64 << 10,
        },
    );
    let captured = tokio::time::timeout(Duration::from_secs(120), run)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    match classify_for(&captured, &cli.schemas, cli.output) {
        AgentOutcome::Succeeded { output, .. } => {
            assert_eq!(output.findings.len(), 1);
            let f = &output.findings[0];
            assert_eq!(f.path.as_deref(), Some("example.py"));
            assert_eq!(f.line, Some(1));
            assert_ne!(f.title, "TITLE");
            assert_ne!(f.body, "BODY");
        }
        AgentOutcome::Failed { kind, detail, .. } => {
            let last = captured
                .stdout
                .split(|b| *b == b'\n')
                .rev()
                .find_map(|s| serde_json::from_slice::<serde_json::Value>(s).ok());
            let text = last
                .as_ref()
                .and_then(|v| v.get("result"))
                .and_then(serde_json::Value::as_str);
            panic!(
                "{}: exit {:?}, result string {}, fenced {}, JSON {}, error {:?}",
                kind.as_str(),
                detail.exit_code,
                text.is_some(),
                text.is_some_and(|s| s.trim().starts_with("```")),
                text.is_some_and(|s| serde_json::from_str::<serde_json::Value>(s).is_ok()),
                detail.api_error_status
            );
        }
        AgentOutcome::Cancelled { .. } => panic!("cancelled"),
    }
}
