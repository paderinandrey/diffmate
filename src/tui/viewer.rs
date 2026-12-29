mod arrange;
mod file;
mod filters;
mod focus;
mod highlight;
pub(in crate::tui) mod hits;
mod jump;
mod layout;
mod movement;
mod place;
mod refresh;
mod render;
mod search;
pub(super) mod source;
#[cfg(test)]
mod tests;
mod tree;

use crate::error::Error;
use crate::pr_url::PrRef;
use crate::store::{Store, patch::Patch, records::Threads, status::DraftView};
use arrange::Layout;
use file::File;
use highlight::Syntax;
use layout::{Entry, Note};
pub(super) use search::QueryPlace;
use std::collections::HashSet;

pub(super) struct Viewer {
    files: Vec<File>,
    pub(super) viewed: HashSet<usize>,
    tree: Option<tree::Tree>,
    pub(super) threads: Option<Threads>,
    pub(super) filters: super::filters::Filters,
    refreshed_at: Option<i64>,
    pr: PrRef,
    head: String,
    base: String,
    file: usize,
    expanded: Option<File>,
    entries: Vec<Entry>,
    cursor: usize,
    scroll: usize,
    horizontal: usize,
    collapsed: HashSet<Note>,
    show_threads: bool,
    pub active: bool,
    pub paired: bool,
    layout: Layout,
    pub height: usize,
    max_scroll: usize,
    focus: Option<usize>,
}

impl Viewer {
    pub async fn open(
        store: &Store,
        draft: &DraftView,
        colors: bool,
    ) -> Result<Option<Box<Self>>, Error> {
        let Some(data) = store.patch(draft.id).await? else {
            return Ok(None);
        };
        let mut viewer =
            tokio::task::spawn_blocking(move || Box::new(Self::build(data, colors))).await?;
        viewer.viewed = store.viewed(draft.id).await?;
        viewer.follow(draft, 0);
        Ok(Some(viewer))
    }

    fn build(data: Patch, colors: bool) -> Self {
        let text = String::from_utf8_lossy(&data.bytes);
        let syntax = colors.then(Syntax::load);
        let mut budget = 128 * 1024;
        let mut files: Vec<_> = crate::diff::files(&text)
            .into_iter()
            .map(|f| File::parse(f, syntax.as_ref(), &mut budget))
            .collect();
        if files.is_empty() {
            files.push(File {
                name: String::new(),
                old: None,
                new: None,
                rows: vec![],
            });
        }
        Self {
            files,
            viewed: HashSet::new(),
            tree: None,
            threads: data.threads,
            filters: super::filters::Filters::default(),
            refreshed_at: None,
            pr: data.pr,
            head: data.head,
            base: data.base,
            file: 0,
            expanded: None,
            entries: vec![],
            cursor: 0,
            scroll: 0,
            horizontal: 0,
            collapsed: HashSet::new(),
            show_threads: true,
            active: false,
            paired: false,
            layout: Layout::Unified,
            height: 0,
            max_scroll: 0,
            focus: None,
        }
    }

    fn current(&self) -> &File {
        self.expanded.as_ref().unwrap_or(&self.files[self.file])
    }
}
