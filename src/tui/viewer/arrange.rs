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

impl Pair {
    pub(super) fn sources(self) -> impl Iterator<Item = usize> {
        self.left
            .into_iter()
            .chain(self.right.filter(|&i| Some(i) != self.left))
    }
}

pub(super) fn pairs(lines: &[Source], split: bool) -> impl Iterator<Item = Pair> {
    let mut removed = 0..0;
    let mut added = 0..0;
    let mut i = 0;
    std::iter::from_fn(move || {
        if removed.is_empty() && added.is_empty() {
            let line = lines.get(i)?;
            if !split || !line.removed() {
                let row = i;
                i += 1;
                return Some(Pair {
                    left: (!line.added()).then_some(row),
                    right: line.right.map(|_| row),
                });
            }
            let first = i;
            while i < lines.len() && lines[i].removed() {
                i += 1;
            }
            removed = first..i;
            let second = i;
            while i < lines.len() && lines[i].added() {
                i += 1;
            }
            added = second..i;
        }
        Some(Pair {
            left: removed.next(),
            right: added.next(),
        })
    })
}
