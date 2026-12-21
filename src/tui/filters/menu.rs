use super::{Filters, Status, Threads, starter};
use ratatui::crossterm::event::KeyCode;
use std::collections::BTreeSet;

const LEVELS: [Option<&str>; 4] = [None, Some("high"), Some("medium"), Some("low")];
const STATES: [Status; 4] = [
    Status::All,
    Status::Open,
    Status::Resolved,
    Status::Outdated,
];

pub(in crate::tui) struct Menu {
    pub pending: Filters,
    pub(super) row: usize,
    pub(super) authors: Vec<Option<String>>,
    pub(super) has_snapshot: bool,
}

fn cycle<T: PartialEq + Clone>(items: &[T], value: &mut T, key: KeyCode) {
    use KeyCode::{End, Home, Left, PageDown, PageUp};
    let at = items.iter().position(|item| item == value).unwrap_or(0);
    let n = items.len();
    let next = match key {
        Home => 0,
        End => n - 1,
        PageUp => at.saturating_sub(10),
        PageDown => (at + 10).min(n - 1),
        Left => (at + n - 1) % n,
        _ => (at + 1) % n,
    };
    value.clone_from(&items[next]);
}

impl Menu {
    pub fn new(applied: &Filters, threads: Option<&Threads>) -> Self {
        let names: BTreeSet<_> = threads
            .iter()
            .flat_map(|t| &t.items)
            .filter_map(starter)
            .chain(applied.author.as_deref())
            .collect();
        let authors = std::iter::once(None)
            .chain(names.into_iter().map(|name| Some(name.to_owned())))
            .collect();
        Self {
            pending: applied.clone(),
            row: 0,
            authors,
            has_snapshot: threads.is_some(),
        }
    }

    pub fn change(&mut self, key: KeyCode) {
        use KeyCode::{BackTab, Char, Down, End, Home, Left, PageDown, PageUp, Right, Tab, Up};
        let fields = if self.has_snapshot { 3 } else { 1 };
        match key {
            Up | BackTab => self.row = (self.row + fields - 1) % fields,
            Down | Tab => self.row = (self.row + 1) % fields,
            Char('0') => self.pending = Filters::default(),
            Left | Right | Home | End | PageUp | PageDown | Char(' ') => match self.row {
                0 => cycle(&LEVELS, &mut self.pending.severity, key),
                1 => cycle(&STATES, &mut self.pending.status, key),
                _ => cycle(&self.authors, &mut self.pending.author, key),
            },
            _ => {}
        }
    }
}
