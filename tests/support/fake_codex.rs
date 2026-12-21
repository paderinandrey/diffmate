use crate::support::{fake_gh::pr_view_json, sandbox::Sandbox, write_executable};
const URL: &str = "https://github.com/o/r/pull/1";
use std::fs;

const HELP: &str = "--ignore-user-config --ignore-rules --strict-config --skip-git-repo-check --ephemeral --no-subagents --json --output-schema --sandbox --model --enable --disable";

pub struct FakeCodex(pub Sandbox);

impl FakeCodex {
    pub fn new() -> Self {
        let s = Sandbox::new();
        let script = format!(
            r#"#!/bin/sh
set -eu
case "$1" in
  --version) echo 'codex-cli 0.179.0'; exit 0;;
  exec) if [ "$2" = "--help" ]; then echo '{HELP}'; exit 0; fi;;
  *) exit 20;;
esac
d='{dir}'
printf '%s\n' "$@" >> "$d/args"
pwd > "$d/cwd"
env > "$d/env"
cat > "$d/prompt"
cat schema.json > "$d/schema"
cat "$d/result"
"#,
            dir = s.root.display()
        );
        write_executable(&s.bin.join("codex"), &script);
        let fake = Self(s);
        fake.configure("auto", "O/R");
        fake.response(
            r#"{"status":"no_findings","findings":[],"limitation":null,"future_improvements":[]}"#,
        );
        fake
    }

    pub fn configure(&self, mode: &str, repo: &str) {
        let dir = self.0.home.join(".config/diffmate");
        fs::create_dir_all(&dir).unwrap();
        let text = format!(
            "[review]\nmode = '{mode}'\ncodex_model='chosen-model'\ncodex_repositories=['{repo}']\n"
        );
        fs::write(dir.join("config.toml"), text).unwrap();
    }

    pub fn response(&self, text: &str) {
        let message = serde_json::json!({"type":"item.completed","item":{"type":"agent_message","phase":"final_answer","text":text}});
        fs::write(
            self.0.root.join("result"),
            format!("{{\"type\":\"turn.started\"}}\n{message}\n{{\"type\":\"turn.completed\"}}\n"),
        )
        .unwrap();
    }

    pub fn read(&self, file: &str) -> String {
        fs::read_to_string(self.0.root.join(file)).unwrap()
    }

    pub fn attributed_pr(&self) {
        let s = &self.0;
        let upstream = s.upstream("o", "r");
        upstream.commit(&[("src/lib.rs", "fn ok() {}")], "base");
        upstream.push_branch("main");
        let head = upstream.commit(
            &[("src/lib.rs", "fn change() {}"), ("AGENTS.md", "untrusted")],
            "Update\n\nCo-Authored-By: Claude <noreply@anthropic.com>",
        );
        upstream.git(&[
            "push",
            "-q",
            upstream.bare.to_str().unwrap(),
            "HEAD:refs/pull/1/head",
        ]);
        s.gh.route(
            &format!("pr view {URL}"),
            &pr_view_json("o", "r", 1, &head, "main", false),
        );
    }
}
