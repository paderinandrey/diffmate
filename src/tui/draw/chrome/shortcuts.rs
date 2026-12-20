use super::Session;
use crate::config::Icons;
use crate::store::status::DraftView;
use crate::tui::draw::{Place, past_findings};
use crate::tui::style::Skin;

fn arrows(skin: Skin) -> &'static str {
    if skin.icons == Icons::Ascii {
        "Up/Dn"
    } else {
        "↑↓"
    }
}

pub(super) fn queue(skin: Skin, session: &Session) -> String {
    if session.rows.is_empty() {
        return " ? help   q quit".into();
    }
    let mut keys = format!(
        " {} select   Enter draft   / search   o GitHub   n re-run   x discard",
        arrows(skin)
    );
    if session
        .rows
        .get(session.selected)
        .is_some_and(|row| row.publication == "pending")
    {
        keys.push_str("   u cancel queued");
    }
    keys.push_str("   ? help   q quit");
    keys
}

pub(super) fn draft(session: &Session, draft: &DraftView, focus: usize) -> String {
    let skin = session.skin;
    if session.in_diff() {
        return " Tab findings   , . file   v layout   g threads   Enter fold   Space context   O editor\n k keep   d drop   e edit   [ ] undecided   p preview   ? help".into();
    }
    let mut keys = String::from(" ");
    if session.viewer.is_some() {
        keys.push_str("Tab diff   ");
    }
    if draft.findings.len() + usize::from(draft.limitation.is_some()) + draft.future.len() > 1 {
        keys.push_str(arrows(skin));
        keys.push_str(" move   ");
    }
    let remaining = draft.findings.iter().any(|f| f.decision == "undecided");
    if focus < draft.findings.len() {
        keys.push_str("k keep   d drop   e edit   ");
        if remaining {
            keys.push_str("K keep rest   ");
        }
    } else if matches!(past_findings(draft, focus), Some(Place::Note(i)) if i < draft.future.len())
    {
        keys.push_str("e edit note   ");
    }
    if remaining {
        keys.push_str("[ ] undecided   ");
    }
    if draft.limitation.is_some() {
        keys.push_str(if draft.included {
            "i exclude limit   "
        } else {
            "i include limit   "
        });
    }
    keys.push_str("p preview   ? help   Esc back");
    if !remaining {
        keys.push_str("\n a approve   r request changes   c comment");
    }
    keys
}
