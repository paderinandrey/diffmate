use super::file::File;
use super::search::{QueryHit, QueryPlace};

pub(super) fn next_hit(
    hits: &[QueryHit],
    files: &[File],
    place: QueryPlace,
    reverse: bool,
) -> Option<usize> {
    if hits.is_empty() {
        return None;
    }
    let order = tree_order(files);
    let here = rank(place, &order);
    let step = if reverse {
        hits.iter()
            .rposition(|hit| rank(place_of(hit), &order) < here)
    } else {
        hits.iter()
            .position(|hit| rank(place_of(hit), &order) > here)
    };
    Some(step.unwrap_or(if reverse { hits.len() - 1 } else { 0 }))
}

pub(in crate::tui) fn place_of(hit: &QueryHit) -> QueryPlace {
    if hit.path {
        QueryPlace::OnPath { file: hit.file }
    } else {
        QueryPlace::OnLine {
            file: hit.file,
            row: hit.row,
        }
    }
}

fn rank(place: QueryPlace, order: &[usize]) -> (usize, u8, usize) {
    let file = match place {
        QueryPlace::BeforeFile { file }
        | QueryPlace::OnPath { file }
        | QueryPlace::OnLine { file, .. } => file,
    };
    let ord = order.iter().position(|&index| index == file).unwrap_or(0);
    match place {
        QueryPlace::BeforeFile { .. } => (ord, 0, 0),
        QueryPlace::OnPath { .. } => (ord, 1, 0),
        QueryPlace::OnLine { row, .. } => (ord, 2, row),
    }
}

pub(super) fn tree_order(files: &[File]) -> Vec<usize> {
    let mut paths: Vec<_> = files
        .iter()
        .enumerate()
        .map(|(index, file)| {
            let parts: Vec<&str> = if file.old.is_none() && file.new.is_none() {
                vec![file.name.as_str()]
            } else {
                file.name.split('/').collect()
            };
            (parts, index)
        })
        .collect();
    paths.sort_unstable();
    paths.into_iter().map(|(_, index)| index).collect()
}

pub(super) fn path_matches(file: &File, needle: &str) -> bool {
    [file.old.as_deref(), file.new.as_deref()]
        .into_iter()
        .flatten()
        .any(|path| !path.is_empty() && match_at(path, needle).is_some())
}

pub(super) fn line_text(line: &ratatui::text::Line<'_>) -> String {
    line.spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect()
}

pub(super) fn match_at(text: &str, needle: &str) -> Option<usize> {
    if needle.is_empty() {
        return None;
    }
    text.to_ascii_lowercase().find(&needle.to_ascii_lowercase())
}
