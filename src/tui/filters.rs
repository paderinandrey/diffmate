mod draw;
mod menu;
mod summary;

use crate::{
    gh::Thread,
    store::{records::Threads, status::DraftView},
};
pub(super) use menu::Menu;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Status {
    #[default]
    All,
    Open,
    Resolved,
    Outdated,
}

impl Status {
    fn label(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Open => "open",
            Self::Resolved => "resolved",
            Self::Outdated => "outdated",
        }
    }
}

#[derive(Clone, Default, PartialEq, Eq)]
pub(super) struct Filters {
    severity: Option<&'static str>,
    status: Status,
    author: Option<String>,
}

fn starter(thread: &Thread) -> Option<&str> {
    thread.comments.first().map(|c| c.author.as_str())
}

impl Filters {
    pub fn ai(&self, severity: &str) -> bool {
        self.severity.is_none_or(|level| level == severity)
    }

    pub fn thread(&self, t: &Thread) -> bool {
        let matches = match self.status {
            Status::All => true,
            Status::Open => !t.resolved,
            Status::Resolved => t.resolved,
            Status::Outdated => t.outdated,
        };
        matches
            && self
                .author
                .as_deref()
                .is_none_or(|name| starter(t) == Some(name))
    }

    pub fn github(&self) -> bool {
        self.status != Status::All || self.author.is_some()
    }

    pub fn active(&self) -> bool {
        self.severity.is_some() || self.github()
    }

    pub fn target(&self, thread: &Thread) -> bool {
        if self.github() {
            self.thread(thread)
        } else {
            !thread.resolved
        }
    }

    pub fn hides_undecided(&self, draft: &DraftView) -> bool {
        draft
            .findings
            .iter()
            .any(|f| f.decision == "undecided" && !self.ai(&f.severity))
    }
}
