use super::{Failure, LABEL, State};

pub(super) fn parse_state(text: &str) -> Result<State, Failure> {
    let invalid = || Failure::Service("cannot read watch state from launchctl print");
    let mut lines = text.trim().lines().filter(|line| !line.trim().is_empty());
    if !lines.next().is_some_and(|header| header.ends_with(" = {")) {
        return Err(invalid());
    }
    let mut lines = lines.peekable();
    let first = *lines.peek().ok_or_else(invalid)?;
    let indent = &first[..first.len() - first.trim_start().len()];
    let mut state = None;
    let mut pid = None;
    for line in lines.filter_map(|line| line.strip_prefix(indent)) {
        if let Some(value) = line.strip_prefix("state = ") {
            state = Some(value.trim());
        } else if let Some(value) = line.strip_prefix("pid = ") {
            pid = value.trim().parse::<u32>().ok().filter(|pid| *pid > 0);
        }
    }
    match state {
        Some("running") => pid.map(State::Running).ok_or_else(invalid),
        None | Some("") => Err(invalid()),
        Some(_) => Ok(State::Idle),
    }
}

pub(super) fn parse_disabled(text: &str) -> Result<bool, Failure> {
    let invalid = || Failure::Service("cannot read autostart from launchctl print-disabled");
    let body = text
        .trim()
        .strip_prefix("disabled services = {")
        .and_then(|rest| rest.strip_suffix('}'))
        .ok_or_else(invalid)?;
    for line in body.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let (name, value) = line.split_once("=>").ok_or_else(invalid)?;
        if name.trim().trim_matches('"') == LABEL {
            return match value.trim() {
                "disabled" | "true" => Ok(true),
                "enabled" | "false" => Ok(false),
                _ => Err(invalid()),
            };
        }
    }
    Ok(false)
}
