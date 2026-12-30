use super::{Panel, Skin};

impl Panel {
    pub(in crate::tui) fn help(skin: Skin) -> Self {
        let p = skin.colors;
        let mut lines = Vec::new();
        for (group, keys) in [
            (
                "Queue",
                &[
                    "Up / Down, k / j    Select a pull request",
                    "Enter               Open its draft",
                    "/                   Search by repo or PR number",
                    "Home / End          First or last item",
                    "L                   Activity Log from queue, draft or diff",
                    "o                   Open PR in browser",
                    "n                   Queue a review",
                    "x                   Discard target",
                ][..],
            ),
            (
                "Draft",
                &[
                    "Up / Down           Move or scroll text",
                    "[ / ]               Previous / next undecided",
                    "k / d               Keep / drop finding",
                    "K                   Keep remaining findings",
                    "e                   Edit finding or note",
                    "i                   Include or exclude what wasn't checked in the review",
                    "p                   Preview the draft",
                    "C                   Compare reviews; Tab switches to code",
                    "Esc                 Return to queue",
                ][..],
            ),
            (
                "Diff",
                &[
                    "Tab                 Switch between findings and code",
                    "/                   Search the saved patch",
                    "f                   Open the changed-file tree",
                    "V                   Mark file viewed / unviewed (tree or code)",
                    "F / 0               Filter review notes / reset filters",
                    "                    Author matches the opening comment",
                    "Up/Down, Left/Right Select entries, fold or expand folders",
                    "Enter, f / Esc      Open selection or return without changes",
                    "{ / }               Previous / next inline AI finding",
                    "t / T               Next / previous open or filtered GitHub thread",
                    "Up / Down           Move between lines and inline comments",
                    "Left / Right        Scroll code horizontally",
                    ", / .               Previous / next file",
                    "Enter               Fold or expand an inline comment",
                    "k / d / e           Keep, drop or edit the selected AI finding",
                    "v                   Toggle unified and side by side",
                    "g                   Toggle GitHub threads",
                    "G                   Refresh GitHub threads for this draft",
                    "H                   Action history for this PR across drafts",
                    "R                   Reply to the selected thread in $EDITOR",
                    "X                   Resolve or reopen the selected thread",
                    "                    Right then Enter to confirm, Esc cancels",
                    "Esc during refresh  Cancel and keep current threads",
                    "Space               Toggle 30 lines of context",
                    "O                   Open a private copy at this revision",
                    "Esc                 Return to findings",
                ][..],
            ),
            (
                "Publication",
                &[
                    "a / r / c           Approve / request changes / comment",
                    "These keys send a current draft once all findings are decided.",
                    "u                   Cancel a queued publication",
                    "y                   Reconcile an unknown publication",
                    "b                   Abandon only after checking GitHub",
                ][..],
            ),
            (
                "General",
                &[
                    "?                   Keyboard shortcuts",
                    "q / Ctrl-C          Quit",
                ][..],
            ),
        ] {
            lines.push((p.accent.bold(), group.into()));
            lines.extend(keys.iter().map(|s| (p.text, (*s).to_owned())));
            lines.push((p.muted, String::new()));
        }
        Self {
            kind: super::Kind::Help,
            lines,
            offset: 0,
        }
    }
}
