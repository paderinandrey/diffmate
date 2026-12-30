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
        return " L activity   ? help   q quit".into();
    }
    let mut keys = format!(
        " {} select   Enter draft   / search   L activity   o GitHub   H history   n re-run   x discard",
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
    if session.viewer.as_ref().is_some_and(|v| v.in_tree()) {
        return format!(
            " {} select   Left/Right folder   Enter open or fold   V viewed   F filters   G refresh   f/Esc back   ? help",
            arrows(skin)
        );
    }
    if session.in_diff() {
        if let Some(resolved) = session.viewer.as_ref().and_then(|v| v.thread_state()) {
            let state = if resolved { "reopen" } else { "resolve" };
            return format!(
                " R reply   X {state}   Enter fold   t/T threads   G refresh   F filters\n Tab findings   H history   f files   v layout   g threads   ? help"
            );
        }
        let decisions = if draft.findings.is_empty() {
            ""
        } else {
            "k keep   d drop   e edit   [ ] undecided   { } AI   "
        };
        return format!(
            " Tab findings   f files   V viewed   F filters   , . file   v layout   g threads   G refresh   Enter fold   Space context   O editor\n {decisions}t/T threads   C compare   p preview   ? help"
        );
    }
    let mut keys = String::from(" F filters   ");
    if session.viewer.is_some() {
        keys.push_str("Tab diff   f files   t/T threads   G refresh   ");
    }
    if draft.findings.len() + usize::from(draft.limitation.is_some()) + draft.future.len() > 1 {
        keys.push_str(arrows(skin));
        keys.push_str(" move   ");
    }
    let remaining = draft.findings.iter().any(|f| f.decision == "undecided");
    if focus < draft.findings.len() {
        keys.push_str("k keep   d drop   e edit   ");
        if remaining && !session.filters().hides_undecided(draft) {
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
            "i exclude limitation   "
        } else {
            "i include limitation   "
        });
    }
    keys.push_str("p preview   H history   C compare   L activity   ? help   Esc back");
    if !remaining {
        keys.push_str("\n a approve   r request changes   c comment");
    }
    keys
}
