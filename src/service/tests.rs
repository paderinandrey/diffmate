mod autostart;
mod session;
mod status;

use super::launchctl::{Launchctl, Operation};
use super::{Failure, execute};
use crate::app::{AppConfig, ProcessInfo};
use crate::cli::ServiceCommand;
use crate::error::Error;
use crate::paths::Paths;
use crate::procenv::InheritedEnv;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::PathBuf;
use tempfile::TempDir;

const RUNNING: &str = "gui/501/dev.diffmate.watch = {
    state = running
    pid = 456
    resource coalition = {
        state = active
        pid = 789
    }
}";
const IDLE: &str = "gui/501/dev.diffmate.watch = {\n\tstate = spawn scheduled\n}";
const DISABLED: &str = "disabled services = {\n\t\"dev.diffmate.watch\" => disabled\n}";
const DEFAULT: &str = "disabled services = {\n\t\"dev.diffmate.watch.other\" => disabled\n}";

type Step<'a> = (Operation<'a>, Result<&'static str, Error>);
struct Fake<'a>(RefCell<VecDeque<Step<'a>>>);

impl Launchctl for Fake<'_> {
    fn run(&self, operation: Operation<'_>) -> impl Future<Output = Result<Vec<u8>, Error>> {
        let (expected, result) = self.0.borrow_mut().pop_front().unwrap();
        assert_eq!(operation, expected);
        std::future::ready(result.map(|text| text.as_bytes().to_vec()))
    }
}

fn failure(detail: &str) -> Error {
    Error::Command {
        program: "launchctl",
        args: "print gui/501/dev.diffmate.watch".into(),
        detail: detail.into(),
    }
}

fn unloaded() -> Step<'static> {
    let error = failure(
        "exit status: 113: Could not find service \"dev.diffmate.watch\" in domain for user gui: 501",
    );
    (Operation::Print, Err(error))
}

async fn invoke<const N: usize>(
    config: &AppConfig,
    command: ServiceCommand,
    steps: [Step<'_>; N],
) -> Result<String, Failure> {
    let cli = Fake(RefCell::new(steps.into()));
    let results = execute(config, command, &cli).await;
    assert!(cli.0.borrow().is_empty());
    let lines = results.into_iter().collect::<Result<Vec<_>, _>>()?;
    Ok(lines.join("\n"))
}

fn fixture() -> (TempDir, AppConfig, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    let config = AppConfig {
        paths: Paths::from_home(home),
        env: InheritedEnv::from_pairs(vec![("HOME".into(), home.into())]),
        process: ProcessInfo {
            pid: 1,
            started_at_ms: 1,
        },
        config_file: home.join("config.toml"),
        settings: crate::config::Settings::default(),
    };
    let plist = home.join("Library/LaunchAgents/dev.diffmate.watch.plist");
    std::fs::create_dir_all(plist.parent().unwrap()).unwrap();
    std::fs::write(&plist, "").unwrap();
    (dir, config, plist)
}
