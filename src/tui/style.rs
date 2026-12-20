mod icons;
mod palette;

use crate::config::{Appearance, Icons};
use crate::procenv::InheritedEnv;
pub(super) use icons::Icon;
use palette::Palette;
use ratatui::style::Style;
use std::time::Duration;
use tokio::time::Instant;

pub(super) const FRAME: Duration = Duration::from_millis(125);

#[derive(Clone, Copy)]
pub(super) struct Skin {
    pub colors: Palette,
    pub icons: Icons,
    pub animations: bool,
    started: Instant,
}

impl Skin {
    pub fn new(options: Appearance, env: &InheritedEnv) -> Self {
        let dumb = env.get("TERM").is_some_and(|value| value == "dumb");
        let plain = dumb || env.get("NO_COLOR").is_some_and(|value| !value.is_empty());
        Self {
            colors: Palette::new(options.theme, plain),
            icons: if dumb { Icons::Ascii } else { options.icons },
            animations: options.animations && !dumb,
            started: Instant::now(),
        }
    }

    pub fn symbol(self, icon: Icon) -> &'static str {
        icon.glyph(self.icons)
    }

    pub fn spinner(self) -> &'static str {
        if !self.animations {
            return self.symbol(Icon::Running);
        }
        let frames = if self.icons == Icons::Ascii {
            ["|", "/", "-", "\\", "|", "/", "-", "\\"]
        } else {
            ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠇"]
        };
        let step = self.started.elapsed().as_millis() / FRAME.as_millis();
        frames[usize::try_from(step % 8).unwrap_or_default()]
    }

    pub fn separator(self) -> &'static str {
        if self.icons == Icons::Ascii {
            "  |  "
        } else {
            "  ·  "
        }
    }

    pub fn status(self, status: &str) -> (Icon, Style) {
        let p = self.colors;
        match status {
            "failed" | "rejected" => (Icon::Failed, p.red),
            "running" | "sending" => (Icon::Running, p.accent),
            "queued" | "pending" => (Icon::Queued, p.yellow),
            "submitted" => (Icon::Submitted, p.teal),
            "succeeded" | "current" => (Icon::Ready, p.green),
            "unknown" | "stale" | "needs_confirmation" => (Icon::Warning, p.orange),
            _ => (Icon::Empty, p.muted),
        }
    }

    pub fn decision(self, decision: &str) -> (Icon, Style) {
        let p = self.colors;
        match decision {
            "kept" => (Icon::Ready, p.green),
            "dropped" => (Icon::Dropped, p.muted),
            "edited" => (Icon::Edited, p.accent),
            _ => (Icon::Undecided, p.text),
        }
    }

    pub fn severity(self, severity: &str) -> (Icon, Style) {
        let p = self.colors;
        match severity {
            "high" => (Icon::High, p.red),
            "medium" => (Icon::Medium, p.yellow),
            _ => (Icon::Low, p.blue),
        }
    }
}
