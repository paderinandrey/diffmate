use super::file::Source;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Layout {
    Unified,
    Paired,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Pair {
    pub left: Option<usize>,
    pub right: Option<usize>,
}

pub(super) fn pairs(lines: &[Source], split: bool) -> Vec<Pair> {
    let mut rows = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = &lines[i];
        if split && line.removed() {
            let first = i;
            while i < lines.len() && lines[i].removed() {
                i += 1;
            }
            let second = i;
            while i < lines.len() && lines[i].added() {
                i += 1;
            }
            for offset in 0..(second - first).max(i - second) {
                rows.push(Pair {
                    left: (first + offset < second).then_some(first + offset),
                    right: (second + offset < i).then_some(second + offset),
                });
            }
        } else {
            rows.push(Pair {
                left: (!line.added()).then_some(i),
                right: line.right.map(|_| i),
            });
            i += 1;
        }
    }
    rows
}
