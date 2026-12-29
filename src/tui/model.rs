use super::confirm::{Offer, Purpose};
use super::spawn::{Browser, BrowserCommand, Editor, EditorCommand, ReapGate};
use crate::app::ProcessInfo;
use crate::error::Error;
use crate::pr_url::PrRef;
use crate::store::Store;
use crate::store::jobs::EnqueueRequest;
use crate::store::records::JobOrigin;
use crate::store::status::{DraftView, QueueRow};
use std::path::PathBuf;
use std::sync::Arc;

mod code;
mod filters;
use super::filters::{Filters, Menu};
mod navigation;
mod reply;
mod source;
mod threads;

enum Screen {
    Queue,
    Draft(Arc<DraftView>),
}

pub(super) struct Session {
    pub rows: Vec<QueueRow>,
    pub(super) skin: super::style::Skin,
    pub(super) viewer: Option<Box<super::viewer::Viewer>>,
    pub(super) filter_menu: Option<Menu>,
    list_filters: Filters,
    pub(super) action_report: Option<(i64, String)>,
    pub(super) watching: bool,
    pub(super) panel: Option<super::panel::Panel>,
    pub(super) search: Option<super::search::Search>,
    pub(super) diff_query: Option<super::diff_search::DiffQuery>,
    pub(super) panel_generation: u64,
    flash: Option<(i64, usize, tokio::time::Instant)>,
    pub selected: usize,
    screen: Screen,
    focus: usize,
    scroll: usize,
    view_width: usize,
    pub(super) presented: Option<super::input::Presented>,
    view_height: usize,
    notice: Option<String>,
    pub(super) publication: Option<Arc<super::follow::Report>>,
    editor: Option<String>,
    file_seq: u64,
    editor_launch: Box<dyn Editor>,
    pub(super) reap: Arc<ReapGate>,
    browser_launch: Box<dyn Browser>,
    cache: PathBuf,
    live: bool,
    repaint: bool,
    confirm: Option<super::confirm::Confirm>,
    pub(super) modal_generation: u64,
    lock_path: PathBuf,
    opener: Option<String>,
    process: ProcessInfo,
}

pub(super) struct Intent {
    pub displayed: Arc<DraftView>,
    pub target: i64,
    pub pr: PrRef,
    pub undecided: Vec<String>,
}

impl Session {
    pub async fn load(store: &Store) -> Result<Self, Error> {
        let reap = Arc::new(ReapGate::new());
        Ok(Self {
            rows: store.queue_rows().await?,
            viewer: None,
            filter_menu: None,
            list_filters: Filters::default(),
            skin: super::style::Skin::new(
                crate::config::Appearance::default(),
                &crate::procenv::InheritedEnv::from_pairs(Vec::new()),
            ),
            watching: false,
            action_report: None,
            panel: None,
            search: None,
            diff_query: None,
            panel_generation: 0,
            flash: None,
            selected: 0,
            screen: Screen::Queue,
            focus: 0,
            scroll: 0,
            view_width: 0,
            presented: None,
            view_height: 0,
            notice: None,
            publication: None,
            editor: None,
            file_seq: 0,
            editor_launch: Box::new(EditorCommand::new(Arc::clone(&reap))),
            reap,
            browser_launch: Box::new(BrowserCommand),
            cache: PathBuf::new(),
            live: false,
            repaint: false,
            confirm: None,
            modal_generation: 0,
            lock_path: PathBuf::new(),
            opener: None,
            process: ProcessInfo {
                pid: std::process::id(),
                started_at_ms: 0,
            },
        })
    }

    pub(super) fn intent(&self) -> Option<Intent> {
        let draft = self.displayed_draft()?;
        let row = self.rows.get(self.selected)?;
        let undecided = draft
            .findings
            .iter()
            .filter(|finding| finding.decision == "undecided")
            .map(|finding| finding.id.clone())
            .collect();
        Some(Intent {
            displayed: Arc::clone(draft),
            target: row.target_id,
            pr: row.pr.clone(),
            undecided,
        })
    }

    pub(super) fn set_notice(&mut self, text: String) {
        self.notice = Some(text);
    }

    pub(super) fn lock_path(&self) -> &std::path::Path {
        &self.lock_path
    }

    pub(super) fn process_info(&self) -> ProcessInfo {
        ProcessInfo {
            pid: self.process.pid,
            started_at_ms: self.process.started_at_ms,
        }
    }

    pub(super) async fn reload_rows(&mut self, store: &Store) -> Result<(), Error> {
        let kept = self.rows.get(self.selected).map(|row| row.target_id);
        let next = store.queue_rows().await?;
        if let Some(search) = &mut self.search {
            search.refresh(&self.rows, &next);
        }
        self.rows = next;
        self.selected = kept
            .and_then(|id| self.rows.iter().position(|row| row.target_id == id))
            .unwrap_or_else(|| self.rows.len().saturating_sub(1).min(self.selected));
        Ok(())
    }

    fn flash_decision(&mut self) {
        self.flash = self
            .draft_id()
            .map(|id| (id, self.focus, tokio::time::Instant::now()));
    }

    pub(super) fn flashing(&self) -> bool {
        self.skin.animations
            && self.flash.is_some_and(|(id, focus, at)| {
                self.draft_id() == Some(id)
                    && self.focus == focus
                    && at.elapsed() < tokio::time::Duration::from_millis(750)
            })
    }

    pub(super) fn take_repaint(&mut self) -> bool {
        std::mem::take(&mut self.repaint)
    }

    pub(super) fn bind_runner(&mut self, process: ProcessInfo, lock: PathBuf) {
        self.process = process;
        self.lock_path = lock;
    }

    #[cfg(test)]
    pub(super) fn arm_actions(&mut self, lock: Option<PathBuf>, opener: Option<String>) {
        if let Some(lock) = lock {
            self.lock_path = lock;
        }
        self.opener = opener;
    }

    pub(super) async fn open_pull(&mut self) -> Result<(), Error> {
        let Some(pr) = self.selected_pr() else {
            return Ok(());
        };
        let url = pr.web_url();
        let program = self.browser().to_owned();
        if let Err(error) = self.browser_launch.launch(&program, &url).await {
            self.notice = Some(format!("could not open the pull request: {error}"));
        }
        Ok(())
    }

    #[cfg(test)]
    pub(super) fn use_editor(&mut self, editor: Box<dyn Editor>) {
        self.editor_launch = editor;
    }

    #[cfg(test)]
    pub(super) fn use_browser(&mut self, browser: Box<dyn Browser>) {
        self.browser_launch = browser;
    }

    pub(super) async fn rerun(&mut self, store: &Store) -> Result<(), Error> {
        let Some(pr) = self.selected_pr() else {
            return Ok(());
        };
        let watching = crate::lock::holder(&self.lock_path).await == Some(crate::lock::Role::Watch);
        let request = EnqueueRequest {
            origin: JobOrigin::Manual,
            force: false,
        };
        store.enqueue_review(&pr, &self.process, request).await?;
        if !watching {
            self.notice = Some("diffmate review or diffmate watch must run it".to_string());
        }
        Ok(())
    }

    fn browser(&self) -> &str {
        self.opener.as_deref().unwrap_or(super::open::PROGRAM)
    }

    pub(super) fn confirming(&self) -> bool {
        self.confirm.is_some()
    }

    pub(super) fn confirm_modal(&self) -> Option<&super::confirm::Confirm> {
        self.confirm.as_ref()
    }

    pub(super) fn ask_discard(&mut self) {
        if let Some(pr) = self.selected_pr() {
            self.show_confirm(super::confirm::Confirm::discard(pr));
        }
    }

    fn show_confirm(&mut self, confirm: super::confirm::Confirm) {
        self.modal_generation += 1;
        self.confirm = Some(confirm);
    }

    pub(super) fn ask_stale(
        &mut self,
        displayed: Arc<DraftView>,
        event: &str,
        sha: &str,
        prompt: String,
    ) {
        let offer = super::confirm::Offer::New {
            displayed,
            event: event.to_string(),
            sha: sha.to_string(),
        };
        self.show_confirm(super::confirm::Confirm::send(prompt, offer));
    }

    pub(super) fn ask_moved(&mut self, draft: i64, publication: &str, sha: &str, prompt: String) {
        let offer = super::confirm::Offer::Moved {
            draft,
            sha: sha.to_string(),
            publication: publication.to_owned(),
        };
        self.show_confirm(super::confirm::Confirm::send(prompt, offer));
    }

    pub(super) fn highlight_confirm(&mut self, safe: bool) {
        if let Some(confirm) = &mut self.confirm {
            confirm.highlighted_safe = safe;
        }
    }

    pub(super) fn cancel_confirm(&mut self) {
        self.confirm = None;
    }

    pub(super) async fn accept_confirm(
        &mut self,
        store: &Store,
    ) -> Result<Option<super::confirm::Offer>, Error> {
        let Some(confirm) = self.confirm.take() else {
            return Ok(None);
        };
        match confirm.purpose {
            Purpose::Send(offer) if !confirm.highlighted_safe => return Ok(Some(offer)),
            Purpose::Send(Offer::Moved {
                publication, sha, ..
            }) => {
                if !store.decline(&publication, &sha).await? {
                    self.already_handled();
                }
            }
            Purpose::Send(Offer::New { .. }) => return Ok(None),
            _ if confirm.highlighted_safe => return Ok(None),
            Purpose::Thread(offer) => {
                self.queue_action(store, *offer).await?;
            }
            Purpose::Cancel(id) => match store.cancel_queued(&id).await? {
                crate::store::publish::CancelQueued::Started => {
                    self.set_notice("it already started".into());
                }
                crate::store::publish::CancelQueued::Absent => self.already_handled(),
                crate::store::publish::CancelQueued::Cancelled => {}
            },
            Purpose::Abandon(id) => {
                if !store.abandon_unknown(&id).await? {
                    self.already_handled();
                }
            }
            Purpose::Discard(pr) => store.discard(&pr).await?,
        }
        self.reload_rows(store).await?;
        Ok(None)
    }

    pub(super) async fn ask_abandon(&mut self, store: &Store) -> Result<(), Error> {
        let Some(target) = self.selected_target() else {
            return Ok(());
        };
        if let Some(id) = store.unknown_publication(target).await?
            && self.same_publication(&id)
        {
            self.show_confirm(super::confirm::Confirm::abandon_unknown(id));
        }
        Ok(())
    }

    fn same_publication(&mut self, id: &str) -> bool {
        if self.publication_report().is_some_and(|p| p.id != id) {
            self.set_notice("the publication changed; check the new attempt first".into());
            return false;
        }
        true
    }

    pub(super) fn already_handled(&mut self) {
        self.set_notice("publication confirmation already handled or changed".into());
    }

    pub(super) async fn ask_cancel(&mut self, store: &Store) -> Result<(), Error> {
        let Some(target) = self.selected_target() else {
            return Ok(());
        };
        match store.publish_gate(target).await? {
            crate::store::publish::Gate::Queued(id) if self.same_publication(&id) => {
                self.show_confirm(super::confirm::Confirm::cancel_queued(id));
            }
            crate::store::publish::Gate::Started => {
                self.set_notice("it already started".to_string());
            }
            crate::store::publish::Gate::Queued(_) | crate::store::publish::Gate::Other => {}
        }
        Ok(())
    }

    pub(super) fn selected_target(&self) -> Option<i64> {
        self.rows.get(self.selected).map(|row| row.target_id)
    }

    fn selected_pr(&self) -> Option<PrRef> {
        self.rows.get(self.selected).map(|row| row.pr.clone())
    }

    pub(super) fn clear_notice(&mut self) {
        self.notice = None;
    }

    pub(super) fn publication_report(&self) -> Option<&Arc<super::follow::Report>> {
        self.publication.as_ref().filter(|p| {
            Some(p.target) == self.selected_target() && p.screen_draft == self.draft_id()
        })
    }

    pub fn notice(&self) -> Option<&str> {
        self.notice.as_deref()
    }

    pub(super) fn prepare(&mut self, editor: Option<String>, cache: PathBuf, live: bool) {
        self.editor = editor;
        self.cache = cache;
        self.live = live;
    }

    pub fn on_draft(&self) -> bool {
        matches!(self.screen, Screen::Draft(_))
    }

    pub fn draft(&self) -> Option<(&DraftView, usize)> {
        match &self.screen {
            Screen::Draft(draft) => Some((draft, self.focus)),
            Screen::Queue => None,
        }
    }

    pub async fn open_draft(&mut self, store: &Store) -> Result<(), Error> {
        if self.on_draft() {
            return Ok(());
        }
        let Some(target) = self.rows.get(self.selected).map(|row| row.target_id) else {
            return Ok(());
        };
        if let Some(draft) = store.latest_draft(target).await? {
            self.attach_viewer(store, &draft).await;
            self.screen = Screen::Draft(draft.into());
            self.focus = 0;
            self.scroll = 0;
        }
        Ok(())
    }

    pub fn close_draft(&mut self) {
        self.close_panel();
        self.diff_query = None;
        self.viewer = None;
        self.action_report = None;
        self.filter_menu = None;
        self.list_filters = Filters::default();
        self.screen = Screen::Queue;
        self.flash = None;
        self.focus = 0;
        self.scroll = 0;
    }

    fn span(&self) -> usize {
        match &self.screen {
            Screen::Queue => self.rows.len(),
            Screen::Draft(draft) => {
                let limitation = usize::from(draft.limitation.is_some());
                draft.findings.len() + limitation + draft.future.len()
            }
        }
    }

    pub(super) fn note_window(&mut self, width: usize, height: usize) {
        self.presented = Some(super::input::Presented::draw(self, self.presented.as_ref()));
        self.view_width = width;
        self.view_height = height;
    }

    pub(super) fn scroll(&self) -> usize {
        self.scroll
    }

    pub fn move_down(&mut self) {
        if self.scroll_by(1) {
            return;
        }
        if self.on_draft() {
            self.move_finding(true);
        } else if self.selected + 1 < self.rows.len() {
            self.selected += 1;
        }
    }

    pub fn move_up(&mut self) {
        if self.scroll_by(-1) {
            return;
        }
        if self.on_draft() {
            self.move_finding(false);
        } else {
            self.selected = self.selected.saturating_sub(1);
        }
    }

    fn scroll_by(&mut self, step: i32) -> bool {
        let Some(limit) = self.scroll_limit() else {
            return false;
        };
        if self.scroll > limit {
            self.scroll = limit;
        }
        if step > 0 && self.scroll < limit {
            self.scroll += 1;
            return true;
        }
        if step < 0 && self.scroll > 0 {
            self.scroll -= 1;
            return true;
        }
        false
    }

    fn scroll_limit(&self) -> Option<usize> {
        if !self.on_draft() || self.view_width == 0 || self.view_height == 0 {
            return None;
        }
        let Screen::Draft(draft) = &self.screen else {
            return None;
        };
        let rows = super::draw::item_rows(draft, self.focus, self.view_width, self.skin);
        Some(rows.saturating_sub(self.view_height))
    }

    pub async fn decide(&mut self, store: &Store, decision: &str) -> Result<(), Error> {
        let Some(id) = self.finding_id() else {
            return Ok(());
        };
        store.set_decision(&id, decision).await?;
        self.flash_decision();
        self.reload(store).await
    }

    pub async fn keep_rest(&mut self, store: &Store) -> Result<(), Error> {
        if self
            .draft()
            .is_some_and(|(draft, _)| self.filters().hides_undecided(draft))
        {
            self.set_notice(
                "Some undecided findings are hidden. Press 0 to reset filters before K.".into(),
            );
            return Ok(());
        }
        let Some(draft_id) = self.draft_id().filter(|_| self.finding_id().is_some()) else {
            return Ok(());
        };
        if store.keep_undecided(draft_id).await? > 0 {
            self.flash_decision();
        }
        self.reload(store).await
    }

    pub async fn edit_selected(&mut self, store: &Store) -> Result<(), Error> {
        let Some(piece) = self.piece() else {
            return Ok(());
        };
        let edited = super::edit::run(
            self.editor.as_deref(),
            &self.cache,
            &piece,
            self.live,
            &mut self.file_seq,
            &*self.editor_launch,
        )
        .await?;
        if self.live {
            self.repaint = true;
        }
        let (saved, path) = match (piece, edited) {
            (_, super::edit::Edited::Message(text)) => {
                self.notice = Some(text.to_string());
                return Ok(());
            }
            (
                super::edit::Piece::Finding(original),
                super::edit::Edited::Finding(title, body, path),
            ) => {
                let saved = store.save_finding_text(&original, &title, &body).await?;
                (saved.is_some(), path)
            }
            (
                super::edit::Piece::Note {
                    draft_id,
                    index,
                    text: original,
                },
                super::edit::Edited::Note(text, path),
            ) => {
                let saved = store
                    .save_future_improvement(draft_id, index, &original, &text)
                    .await?;
                (saved, path)
            }
            _ => return Ok(()),
        };
        if saved {
            self.flash_decision();
            let _ = tokio::fs::remove_file(path).await;
        } else {
            self.set_notice(format!(
                "Draft changed in another session. Your edit is in {}",
                path.display()
            ));
        }
        self.reload(store).await
    }

    pub async fn include_limitation(&mut self, store: &Store) -> Result<(), Error> {
        let Some(draft_id) = self.draft_id() else {
            return Ok(());
        };
        if store.toggle_limitation(draft_id).await?.is_none() {
            self.notice = Some("this draft has no limitation".to_string());
        }
        self.reload(store).await
    }

    pub(super) fn edits_text(&self) -> bool {
        self.piece().is_some()
    }

    fn piece(&self) -> Option<super::edit::Piece> {
        let (draft, focus) = self.draft()?;
        if let Some(finding) = draft.findings.get(focus) {
            return Some(super::edit::Piece::Finding(finding.clone()));
        }
        match super::draw::past_findings(draft, focus)? {
            super::draw::Place::Limitation => None,
            super::draw::Place::Note(index) => Some(super::edit::Piece::Note {
                draft_id: draft.id,
                index,
                text: draft.future.get(index)?.clone(),
            }),
        }
    }

    pub(super) async fn reload(&mut self, store: &Store) -> Result<(), Error> {
        if self.confirming() {
            return Ok(());
        }
        let Some(previous) = self.draft_id() else {
            return Ok(());
        };
        let Some(target) = self.selected_target() else {
            self.close_draft();
            return Ok(());
        };
        if let Some(draft) = store.latest_draft(target).await? {
            if self
                .panel
                .as_ref()
                .is_some_and(|p| p.is_preview() || p.is_comparison())
                && self
                    .displayed_draft()
                    .is_some_and(|old| !old.same_content(&draft))
            {
                self.close_panel();
                self.set_notice("Draft changed. Review the updated content before sending.".into());
            }
            if draft.id != previous {
                self.attach_viewer(store, &draft).await;
                self.focus = 0;
                self.scroll = 0;
            } else if let Some(view) = &mut self.viewer {
                view.viewed = store.viewed(draft.id).await?;
            }
            self.screen = Screen::Draft(draft.into());
        } else {
            self.close_draft();
        }
        Ok(())
    }

    fn finding_id(&self) -> Option<String> {
        let (draft, focus) = self.draft()?;
        Some(draft.findings.get(focus)?.id.clone())
    }

    pub(super) fn displayed_draft(&self) -> Option<&Arc<DraftView>> {
        match &self.screen {
            Screen::Queue => None,
            Screen::Draft(draft) => Some(draft),
        }
    }

    pub(super) fn draft_id(&self) -> Option<i64> {
        self.draft().map(|(draft, _)| draft.id)
    }
}
