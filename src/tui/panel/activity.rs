mod rows;
mod screen;
#[cfg(test)]
mod tests;

use super::{Kind, Panel};
use crate::store::activity::Snapshot;
use ratatui::crossterm::event::KeyCode;

pub(super) struct Feed {
    snapshot: Snapshot,
    first: usize,
    skip: usize,
    skin: super::Skin,
}

impl Feed {
    fn update(&mut self, snapshot: Snapshot) {
        if (self.first > 0 || self.skip > 0)
            && let Some(anchor) = self.snapshot.events.get(self.first)
        {
            self.first = snapshot
                .events
                .iter()
                .position(|event| event.id == anchor.id)
                .unwrap_or_else(|| snapshot.events.len().saturating_sub(1));
        }
        self.snapshot = snapshot;
    }

    pub(super) fn scroll(&mut self, key: KeyCode, width: usize, height: usize) {
        let events = &self.snapshot.events;
        if events.is_empty() {
            return;
        }
        let len = |i: usize| rows::event(&events[i], self.skin, width).len();
        let mut size = len(self.first);
        self.skip = self.skip.min(size.saturating_sub(1));
        let steps = match key {
            KeyCode::PageUp | KeyCode::PageDown => height.saturating_sub(1).max(1),
            _ => 1,
        };
        for _ in 0..steps {
            match key {
                KeyCode::Down | KeyCode::PageDown | KeyCode::Char('j') => {
                    if self.skip + 1 < size {
                        self.skip += 1;
                    } else if self.first + 1 < events.len() {
                        self.first += 1;
                        self.skip = 0;
                        size = len(self.first);
                    }
                }
                KeyCode::Up | KeyCode::PageUp | KeyCode::Char('k') => {
                    if self.skip > 0 {
                        self.skip -= 1;
                    } else if self.first > 0 {
                        self.first -= 1;
                        self.skip = len(self.first).saturating_sub(1);
                    }
                }
                KeyCode::Home => {
                    self.first = 0;
                    self.skip = 0;
                }
                KeyCode::End => {
                    self.first = events.len() - 1;
                    self.skip = 0;
                }
                _ => break,
            }
        }
    }
}

impl Panel {
    pub(in crate::tui) fn activity(snapshot: Snapshot, skin: super::Skin) -> Self {
        Self {
            kind: Kind::Activity(Box::new(Feed {
                snapshot,
                first: 0,
                skip: 0,
                skin,
            })),
            lines: Vec::new(),
            offset: 0,
        }
    }

    pub(in crate::tui) fn is_activity(&self) -> bool {
        matches!(self.kind, Kind::Activity(_))
    }

    pub(in crate::tui) fn update_activity(&mut self, snapshot: Snapshot) {
        if let Kind::Activity(feed) = &mut self.kind {
            feed.update(snapshot);
        }
    }
}
