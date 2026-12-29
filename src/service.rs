mod activity;
mod control;
mod launchctl;
#[cfg(test)]
mod tests;

use crate::app::AppConfig;
use crate::cli::ServiceCommand;
use crate::config;
use crate::error::Error;
use crate::render::sanitize;
use launchctl::{LABEL, Launchctl, State};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const INSTALL: &str =
    "install ~/Library/LaunchAgents/dev.diffmate.watch.plist as shown in docs/install.md";

#[derive(Debug, thiserror::Error)]
enum Failure {
    #[error(transparent)]
    App(#[from] Error),
    #[error(transparent)]
    Config(#[from] config::ConfigError),
    #[error("{0}")]
    Service(&'static str),
}

type Outcome = Result<String, Failure>;

pub(crate) async fn run(config: &AppConfig, command: ServiceCommand) -> ExitCode {
    if !cfg!(target_os = "macos") {
        eprintln!("error: diffmate service requires macOS launchd");
        return ExitCode::FAILURE;
    }
    let mut exit = ExitCode::SUCCESS;
    let cli = launchctl::Live::new(rustix::process::getuid().as_raw());
    for line in execute(config, command, &cli).await {
        match line {
            Ok(text) => println!("{text}"),
            Err(error) => {
                eprintln!("error: {}", sanitize(&error.to_string()).replace('\n', " "));
                exit = ExitCode::FAILURE;
            }
        }
    }
    exit
}

async fn execute(
    config: &AppConfig,
    command: ServiceCommand,
    cli: &impl Launchctl,
) -> Vec<Outcome> {
    match command {
        ServiceCommand::Status => vec![
            launchctl::state(cli).await.map(|state| match state {
                State::Unloaded => format!("{LABEL}: not loaded, not running"),
                State::Idle => format!("{LABEL}: loaded, not running"),
                State::Running(pid) => format!("{LABEL}: loaded, running (PID {pid})"),
            }),
            autostart(config, cli).await,
            activity::report(&config.paths).await.map_err(Failure::from),
        ],
        ServiceCommand::Start => vec![control::start(config, cli).await],
        ServiceCommand::Stop => vec![control::stop(cli).await],
        ServiceCommand::Enable => vec![control::set_autostart(config, cli, true).await],
        ServiceCommand::Disable => vec![control::set_autostart(config, cli, false).await],
    }
}

async fn installed(config: &AppConfig) -> Result<Option<PathBuf>, Error> {
    let home = config.env.get("HOME").ok_or(Error::NoHome)?;
    let path = Path::new(home).join("Library/LaunchAgents/dev.diffmate.watch.plist");
    match tokio::fs::metadata(&path).await {
        Ok(meta) => Ok(meta.is_file().then_some(path)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(Error::io("check watch plist")(error)),
    }
}

async fn autostart(config: &AppConfig, cli: &impl Launchctl) -> Outcome {
    if installed(config).await?.is_none() {
        return Ok(format!("autostart: disabled (missing plist; {INSTALL})"));
    }
    if launchctl::disabled(cli).await? {
        Ok("autostart: disabled".into())
    } else {
        Ok("autostart: enabled".into())
    }
}
