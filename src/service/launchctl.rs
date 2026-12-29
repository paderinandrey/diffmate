mod parse;

use super::Failure;
use crate::error::Error;
use parse::{parse_disabled, parse_state};
use std::path::Path;
use tokio::process::Command;
use tokio::time::{Duration, timeout};

pub(super) const LABEL: &str = "dev.diffmate.watch";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Operation<'a> {
    Print,
    PrintDisabled,
    Bootstrap(&'a Path),
    Kickstart,
    Bootout,
    Enable,
    Disable,
}

pub(super) trait Launchctl {
    async fn run(&self, operation: Operation<'_>) -> Result<Vec<u8>, Error>;
}

pub(super) struct Live {
    domain: String,
    target: String,
}

impl Live {
    pub(super) fn new(uid: u32) -> Self {
        let domain = format!("gui/{uid}");
        let target = format!("{domain}/{LABEL}");
        Self { domain, target }
    }

    fn command(&self, operation: Operation<'_>) -> Command {
        let mut command = Command::new("/bin/launchctl");
        command.env_clear().env("LC_ALL", "C");
        match operation {
            Operation::Print => command.arg("print").arg(&self.target),
            Operation::PrintDisabled => command.arg("print-disabled").arg(&self.domain),
            Operation::Bootstrap(path) => command.arg("bootstrap").arg(&self.domain).arg(path),
            Operation::Kickstart => command.arg("kickstart").arg(&self.target),
            Operation::Bootout => command.arg("bootout").arg(&self.target),
            Operation::Enable => command.arg("enable").arg(&self.target),
            Operation::Disable => command.arg("disable").arg(&self.target),
        };
        command
    }
}

impl Launchctl for Live {
    async fn run(&self, operation: Operation<'_>) -> Result<Vec<u8>, Error> {
        let command = self.command(operation);
        let result = crate::proc::run_tool("launchctl", command);
        timeout(Duration::from_secs(10), result)
            .await
            .map_err(|_| Error::Command {
                program: "launchctl",
                args: LABEL.into(),
                detail: "timed out; check `diffmate service status`".into(),
            })?
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum State {
    Unloaded,
    Idle,
    Running(u32),
}

pub(super) async fn state(cli: &impl Launchctl) -> Result<State, Failure> {
    let bytes = match cli.run(Operation::Print).await {
        Err(Error::Command { detail, .. })
            if detail.contains("Could not find service \"dev.diffmate.watch\"") =>
        {
            return Ok(State::Unloaded);
        }
        result => result?,
    };
    parse_state(&String::from_utf8_lossy(&bytes))
}

pub(super) async fn disabled(cli: &impl Launchctl) -> Result<bool, Failure> {
    let bytes = cli.run(Operation::PrintDisabled).await?;
    parse_disabled(&String::from_utf8_lossy(&bytes))
}

#[cfg(test)]
mod tests;
