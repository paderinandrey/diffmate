use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "diffmate", version)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub(crate) enum Command {
    Review {
        url: String,
        #[arg(long, value_enum)]
        reviewer: Option<crate::config::review::Mode>,
        #[arg(long)]
        force: bool,
    },
    Status,
    Watch,
    Tui,
    Doctor,
    #[command(about = "Manage the macOS watch LaunchAgent")]
    Service {
        #[command(subcommand)]
        command: ServiceCommand,
    },
    #[command(hide = true)]
    Debug {
        #[command(subcommand)]
        command: DebugCommand,
    },
}

#[derive(Subcommand)]
pub(crate) enum ServiceCommand {
    #[command(about = "Show launchd state, autostart and local runner activity")]
    Status,
    #[command(about = "Start watch for this login session")]
    Start,
    #[command(about = "Unload watch for this login session")]
    Stop,
    #[command(about = "Enable autostart at login without starting watch now")]
    Enable,
    #[command(about = "Disable autostart at login without stopping watch now")]
    Disable,
}

#[derive(Subcommand)]
pub(crate) enum DebugCommand {
    Enqueue {
        url: String,
        #[arg(long)]
        automatic: bool,
        #[arg(long)]
        force: bool,
    },
    Discard {
        url: String,
    },
}
