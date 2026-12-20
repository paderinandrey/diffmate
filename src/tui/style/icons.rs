use crate::config::Icons;

#[derive(Clone, Copy)]
pub(in crate::tui) enum Icon {
    Repo,
    Draft,
    Ready,
    Running,
    Queued,
    Failed,
    Submitted,
    Warning,
    Empty,
    High,
    Medium,
    Low,
    Dropped,
    Edited,
    Undecided,
    Note,
    Preview,
    Help,
    Sync,
    Watch,
}

impl Icon {
    pub(super) fn glyph(self, mode: Icons) -> &'static str {
        let (nerd, unicode, emoji, ascii) = match self {
            Self::Repo => ("", "◇", "📁", "#"),
            Self::Draft => ("", "≡", "📄", "="),
            Self::Ready => ("", "✓", "✅", "+"),
            Self::Running => ("", "◉", "⏳", "*"),
            Self::Queued => ("", "◷", "🕒", "~"),
            Self::Failed => ("", "✗", "❌", "!"),
            Self::Submitted => ("", "↗", "📤", "^"),
            Self::Warning => ("", "⚠", "🚧", "!"),
            Self::Empty => ("", "·", "⬜", "-"),
            Self::High => ("", "●", "🔴", "!"),
            Self::Medium => ("", "●", "🟡", "~"),
            Self::Low => ("", "●", "🔵", "-"),
            Self::Dropped => ("", "×", "❎", "x"),
            Self::Edited => ("", "✎", "📝", "*"),
            Self::Undecided => ("", "○", "❔", "?"),
            Self::Note => ("", "◆", "💡", "*"),
            Self::Preview => ("", "◉", "👀", "P"),
            Self::Help => ("", "?", "❓", "?"),
            Self::Sync => ("", "↻", "🔄", "@"),
            Self::Watch => ("", "◉", "📡", "@"),
        };
        match mode {
            Icons::NerdFont => nerd,
            Icons::Unicode => unicode,
            Icons::Emoji => emoji,
            Icons::Ascii => ascii,
        }
    }
}

impl super::Skin {
    pub(in crate::tui) fn progress(self, done: usize, total: usize) -> String {
        let filled = done
            .saturating_mul(12)
            .checked_div(total)
            .unwrap_or(0)
            .min(12);
        let (full, empty) = if self.icons == Icons::Ascii {
            ("#", "-")
        } else {
            ("█", "░")
        };
        format!("{}{}  ", full.repeat(filled), empty.repeat(12 - filled))
    }
}
