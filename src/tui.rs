mod compare;
mod confirm;
mod diff_query;
mod diff_search;
mod draw;
mod edit;
mod filters;
mod follow;
mod input;
mod keys;
use input::Captured;
mod model;
mod open;
mod panel;
mod post;
mod reader;
mod refresh;
mod runner;
mod search;
mod spawn;
mod style;
mod threads;
mod viewer;

#[cfg(test)]
mod tests;
#[cfg(test)]
pub(crate) use runner::serve;
#[cfg(test)]
pub(crate) use tests::fake::Fake;

use crate::app::AppConfig;
use crate::error::Error;
use crate::render::sanitize;
use crate::store::Store;
use model::Session;
use ratatui::crossterm::event::{Event, KeyEvent, KeyEventKind};
#[cfg(test)]
use ratatui::{Terminal, backend::TestBackend};
use std::io::{self, IsTerminal as _, stdout};
use std::process::ExitCode;

pub(crate) async fn run(config: &AppConfig) -> ExitCode {
    if !stdout().is_terminal() {
        eprintln!("error: diffmate tui needs a terminal");
        return ExitCode::FAILURE;
    }
    match show(config).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {}", sanitize(&error.to_string()));
            ExitCode::FAILURE
        }
    }
}

async fn until_shutdown(
    signals: &mut crate::review::signals::Signals,
    work: impl std::future::Future<Output = Result<(), Error>>,
    reap: &spawn::ReapGate,
) -> Result<(), Error> {
    tokio::select! {
        biased;
        _ = signals.next(crate::cancel::StopReason::Shutdown) => {
            reap.drain().await;
            Ok(())
        }
        result = work => result,
    }
}

async fn show(config: &AppConfig) -> Result<(), Error> {
    let store = Store::open(&config.paths).await?;
    let terminal =
        std::cell::RefCell::new(ratatui::try_init().map_err(Error::io("open the terminal"))?);
    let _restore = Restore;
    let mut signals = crate::review::signals::Signals::new()?;
    let mut session = Session::load(&store).await?;
    session.skin = style::Skin::new(config.settings.appearance, &config.env);
    let editor = config
        .env
        .get("EDITOR")
        .and_then(|value| value.to_str())
        .map(str::to_owned);
    session.prepare(editor, config.paths.cache_dir().to_path_buf(), true);
    session.bind_runner(
        crate::app::ProcessInfo {
            pid: config.process.pid,
            started_at_ms: config.process.started_at_ms,
        },
        config.paths.lock(),
    );
    let gh = crate::gh::GhCli::new(&config.env);
    let git = crate::git::GitCli::new(&config.env);
    let paint =
        |session: &mut Session, running| draw_session(&mut terminal.borrow_mut(), session, running);
    let mode = post::Mode::On {
        gh: &gh,
        git: &git,
        paths: &config.paths,
        settings: &config.settings,
        paint_runner: Some(&paint),
    };
    let (tx, mut keys) = tokio::sync::mpsc::channel(16);
    let gate = std::sync::Arc::new(reader::KeyGate::new());
    let reader_gate = std::sync::Arc::clone(&gate);
    let _reader = tokio::task::spawn_blocking(move || read_keys(&tx, &reader_gate));
    let reap = std::sync::Arc::clone(&session.reap);
    until_shutdown(
        &mut signals,
        async {
            loop {
                if session.take_repaint() {
                    terminal
                        .borrow_mut()
                        .clear()
                        .map_err(Error::io("clear the terminal"))?;
                }
                paint(&mut session, false)?;
                let input = keys::WaitingKeys::for_session(&session);
                match wait_for_work(service(&mut session, &store, &mode), &mut keys, input).await? {
                    Turn::Quit => return Ok(()),
                    Turn::Finished(mut queued) => {
                        take_ready(&mut keys, &mut queued)?;
                        paint(&mut session, false)?;
                        if drive_queued(
                            &mut session,
                            &store,
                            &mode,
                            queued,
                            Some((&gate, &mut keys)),
                        )
                        .await?
                        {
                            return Ok(());
                        }
                    }
                }
            }
        },
        &reap,
    )
    .await
}

const SERVICE_TICK: std::time::Duration = std::time::Duration::from_secs(1);

fn draw_session<B>(
    terminal: &mut ratatui::Terminal<B>,
    session: &mut Session,
    running: bool,
) -> Result<(), Error>
where
    B: ratatui::backend::Backend<Error = io::Error>,
{
    let window = std::cell::Cell::new(draw::Window::empty());
    terminal
        .draw(|frame| window.set(draw::screen(frame, session, running)))
        .map_err(Error::io("draw the terminal"))?;
    let window = window.into_inner();
    session.note_window(window.width, window.height);
    Ok(())
}

async fn service<H: crate::gh::Gh, G: crate::git::Git>(
    session: &mut Session,
    store: &Store,
    mode: &post::Mode<'_, H, G>,
) -> Result<(), Error> {
    if let Some(panel) = session.panel.as_mut().filter(|panel| panel.is_activity()) {
        panel.update_activity(store.activity().await?);
    }
    if matches!(mode, post::Mode::Off) {
        return Ok(());
    }
    runner::drive(session, store, mode).await?;
    session.reload_rows(store).await?;
    session.watching =
        crate::lock::holder(session.lock_path()).await == Some(crate::lock::Role::Watch);
    session.reload(store).await?;
    follow::refresh(session, store).await?;
    Box::pin(threads::follow(session, store, mode)).await
}

type LiveReader<'a> = (
    &'a std::sync::Arc<reader::KeyGate>,
    &'a mut tokio::sync::mpsc::Receiver<Result<Option<Captured>, Error>>,
);

async fn apply<H: crate::gh::Gh, G: crate::git::Git>(
    session: &mut Session,
    store: &Store,
    mode: &post::Mode<'_, H, G>,
    key: KeyEvent,
    reader: Option<LiveReader<'_>>,
) -> Result<bool, Error> {
    session.clear_notice();
    if session.navigate(key)? {
        return Ok(false);
    }
    match keys::on_key(session, key) {
        keys::Command::Quit => Ok(true),
        keys::Command::Open => {
            session.open_draft(store).await?;
            follow::refresh(session, store).await?;
            Ok(false)
        }
        keys::Command::Back => {
            session.close_draft();
            Ok(false)
        }
        keys::Command::Down => {
            session.move_down();
            Ok(false)
        }
        keys::Command::Up => {
            session.move_up();
            Ok(false)
        }
        keys::Command::Keep => {
            session.decide(store, "kept").await?;
            Ok(false)
        }
        keys::Command::Drop => {
            session.decide(store, "dropped").await?;
            Ok(false)
        }
        keys::Command::KeepRest => {
            session.keep_rest(store).await?;
            Ok(false)
        }
        keys::Command::Edit => edit_key(session, store, reader).await,
        keys::Command::Reply => Box::pin(threads::start(session, mode, reader, true)).await,
        keys::Command::ToggleThread => Box::pin(threads::start(session, mode, reader, false)).await,
        keys::Command::RefreshThreads => Box::pin(refresh::run(session, store, mode, reader)).await,
        keys::Command::Compare => Box::pin(compare::open(session, store, mode)).await,
        keys::Command::Viewed => session.toggle_viewed(store).await,
        keys::Command::Context => {
            Box::pin(session.source(mode, false)).await;
            Ok(false)
        }
        keys::Command::OpenSource => source_key(session, mode, reader).await,
        keys::Command::Include => {
            session.include_limitation(store).await?;
            Ok(false)
        }
        keys::Command::Discard => {
            session.ask_discard();
            Ok(false)
        }
        keys::Command::Activity => activity_log(session, store).await,
        keys::Command::History => thread_history(session, store).await,
        keys::Command::OpenPr => {
            session.open_pull().await?;
            Ok(false)
        }
        keys::Command::Rerun => {
            session.rerun(store).await?;
            Ok(false)
        }
        keys::Command::Unpublish => {
            session.ask_cancel(store).await?;
            Ok(false)
        }
        keys::Command::Reconcile => post::reconcile(session, store, mode, reader).await,
        keys::Command::Abandon => {
            session.ask_abandon(store).await?;
            Ok(false)
        }
        keys::Command::Approve => post::send(session, store, mode, "APPROVE", reader).await,
        keys::Command::Request => post::send(session, store, mode, "REQUEST_CHANGES", reader).await,
        keys::Command::Comment => post::send(session, store, mode, "COMMENT", reader).await,
        keys::Command::Cancel => {
            session.cancel_confirm();
            Ok(false)
        }
        keys::Command::Accept => {
            if let Some(offer) = session.accept_confirm(store).await? {
                return post::commit(session, store, mode, offer, reader).await;
            }
            Ok(false)
        }
        keys::Command::Safer => {
            session.highlight_confirm(true);
            Ok(false)
        }
        keys::Command::Riskier => {
            session.highlight_confirm(false);
            Ok(false)
        }
        keys::Command::Ignored => Ok(false),
    }
}

async fn activity_log(session: &mut Session, store: &Store) -> Result<bool, Error> {
    let events = store.activity().await?;
    session.panel = Some(panel::Panel::activity(events, session.skin));
    session.panel_generation += 1;
    Ok(false)
}

async fn thread_history(session: &mut Session, store: &Store) -> Result<bool, Error> {
    if let Some(row) = session.rows.get(session.selected) {
        let receipts = store.thread_history(row.target_id).await?;
        session.panel = Some(panel::Panel::history(
            session.skin,
            row.label.clone(),
            receipts,
        ));
        session.panel_generation += 1;
    }
    Ok(false)
}

async fn source_key<H, G: crate::git::Git>(
    session: &mut Session,
    mode: &post::Mode<'_, H, G>,
    reader: Option<LiveReader<'_>>,
) -> Result<bool, Error> {
    if let Some((gate, keys)) = reader {
        pause_for_editor(gate, keys, async {
            Box::pin(session.source(mode, true)).await;
            discard_pending_keys();
        })
        .await;
    } else {
        Box::pin(session.source(mode, true)).await;
    }
    Ok(false)
}
async fn edit_key(
    session: &mut Session,
    store: &Store,
    reader: Option<LiveReader<'_>>,
) -> Result<bool, Error> {
    if let Some((gate, keys)) = reader.filter(|_| session.edits_text()) {
        pause_for_editor(gate, keys, async {
            let edited = session.edit_selected(store).await;
            discard_pending_keys();
            edited
        })
        .await?;
    } else {
        session.edit_selected(store).await?;
    }
    Ok(false)
}

struct Restore;

impl Drop for Restore {
    fn drop(&mut self) {
        ratatui::restore();
    }
}

#[derive(Debug)]
enum Turn {
    Finished(Vec<Captured>),
    Quit,
}

async fn finish_or_quit<F>(
    work: F,
    keys: &mut tokio::sync::mpsc::Receiver<Result<Option<Captured>, Error>>,
) -> Result<Turn, Error>
where
    F: std::future::Future<Output = Result<(), Error>>,
{
    wait_for_work(work, keys, keys::WaitingKeys::Commands).await
}

async fn wait_for_work(
    work: impl std::future::Future<Output = Result<(), Error>>,
    keys: &mut tokio::sync::mpsc::Receiver<Result<Option<Captured>, Error>>,
    mut input: keys::WaitingKeys,
) -> Result<Turn, Error> {
    tokio::pin!(work);
    let mut queued = Vec::new();
    loop {
        tokio::select! {
            biased;
            result = &mut work => {
                result?;
                return Ok(Turn::Finished(queued));
            }
            incoming = keys.recv() => {
                if let Some(key) = incoming.ok_or_else(key_stopped)?? {
                    if input.quit_now(&key.key) {
                        return Ok(Turn::Quit);
                    }
                    queued.push(key);
                }
            }
        }
    }
}

async fn animate<T>(
    session: &mut Session,
    paint: Option<&runner::PaintRunner<'_>>,
    running: bool,
    work: impl std::future::Future<Output = Result<T, Error>>,
) -> Result<T, Error> {
    let Some(paint) = paint.filter(|_| session.skin.animations) else {
        return work.await;
    };
    let active = running
        || (!session.on_draft()
            && session.panel.is_none()
            && session.search.is_none()
            && !session.confirming()
            && session.rows.iter().any(|r| r.activity.is_some()));
    tokio::pin!(work);
    while active || session.flashing() {
        tokio::select! {
            biased;
            done = &mut work => return done,
            () = tokio::time::sleep(style::FRAME) => paint(session, running)?,
        }
    }
    work.await
}

async fn drive_queued<H: crate::gh::Gh, G: crate::git::Git>(
    session: &mut Session,
    store: &Store,
    mode: &post::Mode<'_, H, G>,
    queued: Vec<Captured>,
    mut reader: Option<LiveReader<'_>>,
) -> Result<bool, Error> {
    if queued.is_empty() {
        let paint = match mode {
            post::Mode::On { paint_runner, .. } => *paint_runner,
            post::Mode::Off => None,
        };
        let next = next_ready(&mut reader);
        let incoming = animate(session, paint, false, next).await?;
        if let Some(key) = incoming {
            return dispatch(session, store, mode, key, reader).await;
        }
        return Ok(false);
    }
    for key in queued {
        if dispatch(session, store, mode, key, live(&mut reader)).await? {
            return Ok(true);
        }
    }
    Ok(false)
}

async fn dispatch<H: crate::gh::Gh, G: crate::git::Git>(
    session: &mut Session,
    store: &Store,
    mode: &post::Mode<'_, H, G>,
    key: Captured,
    reader: Option<LiveReader<'_>>,
) -> Result<bool, Error> {
    let mut input = keys::WaitingKeys::for_session(session);
    if input.quit_now(&key.key) {
        return Ok(true);
    }
    let shown = session.presented.as_ref();
    if !matches!(input, keys::WaitingKeys::Search)
        && !shown.is_some_and(|frame| frame.accepts(session, &key))
    {
        let message = if session.confirming() {
            "the confirmation changed; choose again"
        } else if !session.on_draft() {
            "the queue changed; choose again"
        } else if shown.is_some_and(|frame| !frame.same_draft(session)) {
            "the open draft changed"
        } else {
            "Key ignored. Check the selection and try again."
        };
        session.set_notice(message.into());
        return Ok(false);
    }
    apply(session, store, mode, key.key, reader).await
}

fn live<'short, 'long: 'short>(
    reader: &'short mut Option<LiveReader<'long>>,
) -> Option<LiveReader<'short>> {
    reader.as_mut().map(|(gate, keys)| (*gate, &mut **keys))
}

async fn next_ready(reader: &mut Option<LiveReader<'_>>) -> Result<Option<Captured>, Error> {
    let Some((_, keys)) = reader.as_mut() else {
        return Ok(None);
    };
    next_key(keys).await
}

fn take_ready(
    keys: &mut tokio::sync::mpsc::Receiver<Result<Option<Captured>, Error>>,
    queued: &mut Vec<Captured>,
) -> Result<(), Error> {
    loop {
        match keys.try_recv() {
            Ok(Ok(Some(key))) => queued.push(key),
            Ok(Ok(None)) => {}
            Ok(Err(error)) => return Err(error),
            Err(tokio::sync::mpsc::error::TryRecvError::Empty) => return Ok(()),
            Err(tokio::sync::mpsc::error::TryRecvError::Disconnected) => {
                return Err(key_stopped());
            }
        }
    }
}

async fn next_key(
    keys: &mut tokio::sync::mpsc::Receiver<Result<Option<Captured>, Error>>,
) -> Result<Option<Captured>, Error> {
    incoming_key(keys.recv().await)
}

fn incoming_key(
    incoming: Option<Result<Option<Captured>, Error>>,
) -> Result<Option<Captured>, Error> {
    incoming.ok_or_else(key_stopped)?
}

fn key_stopped() -> Error {
    Error::io("read a key")(io::Error::other("key reader stopped"))
}

// crossterm::event::poll blocks in the kernel and cannot be cancelled.
fn read_keys(
    tx: &tokio::sync::mpsc::Sender<Result<Option<Captured>, Error>>,
    gate: &reader::KeyGate,
) {
    pump(tx, gate, read_one);
}

fn pump(
    tx: &tokio::sync::mpsc::Sender<Result<Option<Captured>, Error>>,
    gate: &reader::KeyGate,
    mut read_one: impl FnMut() -> Result<Option<KeyEvent>, Error>,
) {
    loop {
        match gate.checkpoint() {
            reader::Step::Stop => break,
            reader::Step::Skip => continue,
            reader::Step::Run => {}
        }
        let event = read_one().map(|key| key.map(Captured::from));
        match gate.checkpoint() {
            reader::Step::Stop => break,
            reader::Step::Skip => continue,
            reader::Step::Run => {}
        }
        let failed = event.is_err();
        if tx.blocking_send(event).is_err() || failed {
            gate.stop();
            break;
        }
    }
}

async fn pause_for_editor<T>(
    gate: &std::sync::Arc<reader::KeyGate>,
    keys: &mut tokio::sync::mpsc::Receiver<Result<Option<Captured>, Error>>,
    edit: impl std::future::Future<Output = T>,
) -> T {
    let mut stop = StopGate(Some(gate));
    let waiting = std::sync::Arc::clone(gate);
    let pause = tokio::task::spawn_blocking(move || waiting.suspend_and_wait());
    tokio::pin!(pause);
    let mut closed = false;
    loop {
        tokio::select! {
            biased;
            joined = &mut pause => {
                let _ = joined;
                break;
            }
            incoming = keys.recv(), if !closed => {
                closed = incoming.is_none();
            }
        }
    }
    while keys.try_recv().is_ok() {}
    stop.0 = None;
    let _resume = Resume(gate);
    edit.await
}

struct StopGate<'a>(Option<&'a reader::KeyGate>);

impl Drop for StopGate<'_> {
    fn drop(&mut self) {
        if let Some(gate) = self.0.take() {
            gate.stop();
        }
    }
}

struct Resume<'a>(&'a reader::KeyGate);

impl Drop for Resume<'_> {
    fn drop(&mut self) {
        self.0.resume();
    }
}

fn discard_pending_keys() {
    let poll = ratatui::crossterm::event::poll;
    let read = ratatui::crossterm::event::read;
    while poll(std::time::Duration::ZERO).unwrap_or(false) {
        if read().is_err() {
            break;
        }
    }
}

fn read_one() -> Result<Option<KeyEvent>, Error> {
    if !ratatui::crossterm::event::poll(SERVICE_TICK).map_err(Error::io("read a key"))? {
        return Ok(None);
    }
    loop {
        if let Event::Key(key) =
            ratatui::crossterm::event::read().map_err(Error::io("read a key"))?
            && key.kind == KeyEventKind::Press
        {
            return Ok(Some(key));
        }
        if !ratatui::crossterm::event::poll(std::time::Duration::ZERO)
            .map_err(Error::io("read a key"))?
        {
            return Ok(None);
        }
    }
}

#[cfg(test)]
pub(crate) async fn run_scripted(
    store: &Store,
    keys: &[KeyEvent],
    backend: TestBackend,
) -> Result<TestBackend, Error> {
    run_scripted_with(store, keys, backend, None, None).await
}

#[cfg(test)]
pub(crate) async fn run_scripted_with(
    store: &Store,
    keys: &[KeyEvent],
    backend: TestBackend,
    editor: Option<&str>,
    cache: Option<&std::path::Path>,
) -> Result<TestBackend, Error> {
    let mut terminal = Terminal::new(backend).unwrap_or_else(|error| match error {});
    let mut session = Session::load(store).await?;
    if let Some(dir) = cache {
        session.prepare(editor.map(str::to_owned), dir.to_path_buf(), false);
    }
    draw_scripted(&mut terminal, &mut session);
    for key in keys {
        if dispatch(&mut session, store, &idle(), (*key).into(), None).await? {
            break;
        }
        draw_scripted(&mut terminal, &mut session);
    }
    Ok(terminal.backend().clone())
}

#[cfg(test)]
pub(crate) async fn run_scripted_actions(
    store: &Store,
    keys: &[KeyEvent],
    backend: TestBackend,
    lock: Option<&std::path::Path>,
    opener: Option<&str>,
) -> Result<TestBackend, Error> {
    let mut terminal = Terminal::new(backend).unwrap_or_else(|error| match error {});
    let mut session = Session::load(store).await?;
    session.arm_actions(
        lock.map(std::path::Path::to_path_buf),
        opener.map(str::to_owned),
    );
    draw_scripted(&mut terminal, &mut session);
    for key in keys {
        if dispatch(&mut session, store, &idle(), (*key).into(), None).await? {
            break;
        }
        draw_scripted(&mut terminal, &mut session);
    }
    Ok(terminal.backend().clone())
}

#[cfg(test)]
pub(crate) async fn run_scripted_publish<H: crate::gh::Gh, G: crate::git::Git>(
    store: &Store,
    keys: &[KeyEvent],
    backend: TestBackend,
    paths: &crate::paths::Paths,
    gh: &H,
    git: &G,
    settings: &crate::config::Settings,
) -> Result<TestBackend, Error> {
    let mut terminal = Terminal::new(backend).unwrap_or_else(|error| match error {});
    let mut session = Session::load(store).await?;
    session.bind_runner(
        crate::app::ProcessInfo {
            pid: 7,
            started_at_ms: 8,
        },
        paths.lock(),
    );
    let mode = post::Mode::On {
        gh,
        git,
        paths,
        settings,
        paint_runner: None,
    };
    service(&mut session, store, &mode).await?;
    draw_scripted(&mut terminal, &mut session);
    for key in keys {
        if dispatch(&mut session, store, &mode, (*key).into(), None).await? {
            break;
        }
        service(&mut session, store, &mode).await?;
        draw_scripted(&mut terminal, &mut session);
    }
    Ok(terminal.backend().clone())
}

#[cfg(test)]
fn idle() -> post::Mode<'static, crate::gh::GhCli, crate::git::GitCli> {
    post::Mode::Off
}

#[cfg(test)]
fn draw_scripted(terminal: &mut Terminal<TestBackend>, session: &mut Session) {
    let window = std::cell::Cell::new(draw::Window::empty());
    if let Err(error) = terminal.draw(|frame| window.set(draw::screen(frame, session, false))) {
        match error {}
    }
    let window = window.into_inner();
    session.note_window(window.width, window.height);
}
