use super::rows::time;
use crate::store::activity::Snapshot;
use crate::tui::style::Skin;
use ratatui::style::Style;

pub(super) fn bars(
    log: &Snapshot,
    skin: Skin,
    watching: bool,
    width: usize,
) -> Vec<(String, Style)> {
    let p = skin.colors;
    let sep = skin.separator();
    let watch = if watching {
        "Watching"
    } else {
        "Watch offline"
    };
    let title = if width >= 50 {
        format!(" Activity Log{sep}{watch}{sep}UTC{sep}Read only")
    } else if width >= 32 {
        format!(" Activity Log  UTC  {watch}")
    } else {
        " Activity Log  UTC".into()
    };
    let mut bars = vec![(title, p.panel.patch(p.accent).bold())];
    if let Some((at, error)) = &log.error {
        let reason = crate::render::sanitize(error).replace(['\n', '\r', '\t'], " ");
        let at = time(*at);
        if width < 72 {
            bars.push((format!(" Poll failed  {at}Z"), p.orange.bold()));
            bars.push((format!(" {reason}"), p.orange));
        } else {
            bars.push((format!(" Poll failed  {reason}{sep}{at}"), p.orange.bold()));
        }
    }
    if let Some((at, count)) = log.success {
        let when = time(at);
        let age = crate::status::ago(crate::store::now_ms().saturating_sub(at));
        if width < 83 {
            bars.push((format!(" Last OK  {when}Z"), p.teal));
            bars.push((format!(" Direct requests  {count}{sep}{age}"), p.muted));
        } else {
            bars.push((
                format!(" Last successful poll  {when} ({age}){sep}Direct requests  {count}"),
                p.teal,
            ));
        }
    } else {
        bars.push((" No successful GitHub poll yet".into(), p.muted));
    }
    bars
}
