mod gh_auth;
mod grok;
mod lock_line;
#[cfg(test)]
mod proc_locks;
mod schema;
mod seam;
#[cfg(test)]
#[path = "doctor/seam_tests.rs"]
mod seam_tests;
mod storage;
mod which;

use crate::app::AppConfig;
use crate::render::sanitize;
use std::process::ExitCode;

pub(crate) struct Check {
    passed: bool,
    text: String,
}

impl Check {
    pub(super) fn pass(text: impl Into<String>) -> Self {
        Self {
            passed: true,
            text: text.into(),
        }
    }

    pub(super) fn fail(text: impl Into<String>) -> Self {
        Self {
            passed: false,
            text: text.into(),
        }
    }
}

fn print_line(text: &str) {
    let clean = sanitize(text).replace(['\n', '\r'], " ");
    println!("{clean}");
}

pub(crate) async fn run(config: &AppConfig) -> ExitCode {
    let auth = gh_auth::Live::new(config);
    let (storage, settings) = storage::check(config).await;
    let mode = settings.grok_output;
    let agent = grok::Live::new(config, mode);
    let (schema, rejected) = schema::check(config).await;
    let mut checks = vec![gh_auth::check(&auth).await];
    if settings.review.mode != crate::config::review::Mode::Codex {
        let mut grok = grok::check(&agent).await;
        if grok.passed && mode == crate::config::GrokOutput::Cursor {
            grok = Check::pass("grok: ok — cursor mode, local JSON validation (no model call)");
        } else if grok.passed && rejected {
            grok = Check::fail(format!(
                "grok: last review failed — {}",
                crate::agent::envelope::CURSOR_REJECTION
            ));
        }
        checks.push(grok);
    }
    if !settings.review.codex_repositories.is_empty() {
        let env = crate::agent::codex::environment(config);
        checks.push(match crate::agent::codex::probe(&env, None).await {
            Ok(true) => Check::pass("codex: ok — CLI flags only (no login or model check)"),
            Ok(false) => Check::fail("codex: probe did not finish"),
            Err(error) => Check::fail(format!("codex: {error}")),
        });
    }
    checks.extend([storage, lock_line::check(config).await, schema]);
    let passed = checks.iter().all(|check| check.passed);
    for check in &checks {
        print_line(&check.text);
    }
    if passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
