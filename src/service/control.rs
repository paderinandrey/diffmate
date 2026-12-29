use super::launchctl::{self, Launchctl, Operation, State};
use super::{Failure, INSTALL, Outcome, installed};
use crate::{app::AppConfig, config, error::Error};

pub(super) async fn start(config: &AppConfig, cli: &impl Launchctl) -> Outcome {
    let state = launchctl::state(cli).await?;
    if let State::Running(pid) = state {
        return Ok(format!("watch is already running (PID {pid})"));
    }
    let plist = installed(config).await?.ok_or(Failure::Service(INSTALL))?;
    if launchctl::disabled(cli).await? {
        return Err(Failure::Service(
            "watch is disabled; run `diffmate service enable` first",
        ));
    }
    let path = config.config_file.clone();
    tokio::task::spawn_blocking(move || config::load(&path))
        .await
        .map_err(Error::from)??;
    let operation = if state == State::Idle {
        Operation::Kickstart
    } else {
        Operation::Bootstrap(&plist)
    };
    cli.run(operation).await?;
    Ok("watch start requested for this login session".into())
}

pub(super) async fn stop(cli: &impl Launchctl) -> Outcome {
    if launchctl::state(cli).await? == State::Unloaded {
        return Ok("watch is already unloaded".into());
    }
    cli.run(Operation::Bootout).await?;
    Ok("watch unloaded for this login session".into())
}

pub(super) async fn set_autostart(
    config: &AppConfig,
    cli: &impl Launchctl,
    enable: bool,
) -> Outcome {
    if enable && installed(config).await?.is_none() {
        return Err(Failure::Service(INSTALL));
    }
    let current = !launchctl::disabled(cli).await?;
    if current != enable {
        let operation = if enable {
            Operation::Enable
        } else {
            Operation::Disable
        };
        cli.run(operation).await?;
    }
    let setting = if enable { "enabled" } else { "disabled" };
    Ok(format!("autostart: {setting}"))
}
