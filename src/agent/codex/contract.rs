use std::ffi::OsString;

pub(super) const FLAGS: &[&str] = &[
    "--ignore-user-config",
    "--ignore-rules",
    "--strict-config",
    "--skip-git-repo-check",
    "--ephemeral",
    "--no-subagents",
    "--json",
];

const DISABLED: &[&str] = &[
    "apps",
    "plugins",
    "hooks",
    "shell_tool",
    "unified_exec",
    "multi_agent",
    "multi_agent_v2",
    "shell_snapshot",
    "code_mode",
    "goals",
    "view_image",
    "image_generation",
];

pub(super) fn args(model: &str) -> Vec<OsString> {
    let mut args = vec![OsString::from("exec")];
    args.extend(FLAGS.iter().map(OsString::from));
    args.extend(
        [
            "--sandbox",
            "read-only",
            "--model",
            model,
            "--output-schema",
            "schema.json",
        ]
        .map(OsString::from),
    );
    for opt in DISABLED {
        args.extend(["--disable", opt].map(OsString::from));
    }
    args.extend(["--enable", "skip_host_skill_discovery"].map(OsString::from));
    for option in [
        "web_search=\"disabled\"",
        "approval_policy=\"never\"",
        "project_doc_max_bytes=0",
        "mcp_servers={}",
        "analytics.enabled=false",
        "feedback.enabled=false",
    ] {
        args.extend(["-c", option].map(OsString::from));
    }
    args.push("-".into());
    args
}
