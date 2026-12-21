use super::{Entry, Note, Viewer};
use crate::{
    gh::Thread,
    store::{records::Threads, status::DraftView},
};

fn same_thread(a: &Thread, b: &Thread) -> bool {
    if let Some(id) = &a.id {
        return b.id.as_ref() == Some(id);
    }
    a.path == b.path
        && a.side == b.side
        && a.line == b.line
        && a.comments
            .first()
            .zip(b.comments.first())
            .is_some_and(|(x, y)| {
                x.author == y.author && x.created_at == y.created_at && x.body == y.body
            })
}

fn index(item: Entry) -> Option<usize> {
    match item {
        Entry::Inline(Note::Thread(i)) | Entry::Detached(i) => Some(i),
        _ => None,
    }
}

impl Viewer {
    pub(super) fn github_label(&self) -> String {
        self.refreshed_at.map_or_else(
            || "GitHub snapshot".into(),
            |time| {
                let age = crate::status::ago(crate::store::now_ms().saturating_sub(time));
                format!("GitHub refreshed {age}")
            },
        )
    }

    pub fn refresh(&mut self, draft: &DraftView, threads: Threads) -> String {
        let selected = self.entries[self.cursor];
        let nearest = self.entries[..=self.cursor]
            .iter()
            .rev()
            .find(|row| matches!(row, Entry::Code(_)))
            .copied();
        let mapped = |i: usize| {
            let old = self.threads.as_ref()?.items.get(i)?;
            let mut matches = threads
                .items
                .iter()
                .enumerate()
                .filter(|(_, t)| same_thread(old, t));
            let (n, _) = matches.next()?;
            matches.next().is_none().then_some(n)
        };
        let active = index(selected).and_then(mapped);
        self.collapsed = self
            .collapsed
            .iter()
            .filter_map(|note| match note {
                Note::Agent(_) => Some(*note),
                Note::Thread(i) => mapped(*i).map(Note::Thread),
            })
            .collect();
        let open = threads.items.iter().filter(|t| !t.resolved).count();
        let mut message = format!("GitHub refreshed. {open} open of {}.", threads.items.len());
        if !threads.matched {
            message.push_str(" PR head changed. Threads shown separately.");
        }
        if threads.truncated {
            message.push_str(" Partial snapshot.");
        }
        if !self.show_threads {
            message.push_str(" Press g in the diff to show threads.");
        }
        self.threads = Some(threads);
        self.refreshed_at = Some(crate::store::now_ms());
        self.rebuild(draft);
        self.cursor = self
            .entries
            .iter()
            .position(|&row| {
                if index(selected).is_some() {
                    active.is_some() && index(row) == active
                } else {
                    row == selected
                }
            })
            .or_else(|| nearest.and_then(|code| self.entries.iter().position(|&e| e == code)))
            .unwrap_or(0);
        self.scroll = 0;
        self.max_scroll = 0;
        self.recount(draft);
        message
    }
}
