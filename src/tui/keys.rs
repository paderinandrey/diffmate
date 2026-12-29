use super::model::Session;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub(super) enum Command {
    Quit,
    Open,
    Back,
    Down,
    Up,
    Keep,
    Drop,
    KeepRest,
    Edit,
    OpenSource,
    RefreshThreads,
    Reply,
    ToggleThread,
    Context,
    Compare,
    Viewed,
    Include,
    Discard,
    OpenPr,
    History,
    Activity,
    Rerun,
    Unpublish,
    Reconcile,
    Abandon,
    Approve,
    Request,
    Comment,
    Accept,
    Cancel,
    Safer,
    Riskier,
    Ignored,
}

pub(super) fn quits(key: &KeyEvent) -> bool {
    WaitingKeys::Commands.quit_now(key)
}

pub(super) enum WaitingKeys {
    Commands,
    Searchable,
    Search,
}

impl WaitingKeys {
    pub fn for_session(session: &Session) -> Self {
        if session.diff_prompt_open() || session.search.is_some() {
            Self::Search
        } else if session.confirming()
            || session.panel.is_some()
            || session.filter_menu.is_some()
            || (session.on_draft() && session.viewer.is_none())
        {
            Self::Commands
        } else {
            Self::Searchable
        }
    }

    pub fn quit_now(&mut self, key: &KeyEvent) -> bool {
        if key.modifiers.contains(KeyModifiers::CONTROL)
            && matches!(key.code, KeyCode::Char('c' | 'C'))
        {
            return true;
        }
        if key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SUPER)
        {
            return false;
        }
        if matches!(self, Self::Searchable) && key.code == KeyCode::Char('/') {
            *self = Self::Search;
        }
        !matches!(self, Self::Search) && key.code == KeyCode::Char('q')
    }
}

pub(super) fn on_key(session: &Session, key: KeyEvent) -> Command {
    if quits(&key) {
        return Command::Quit;
    }
    if key
        .modifiers
        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SUPER)
    {
        return Command::Ignored;
    }
    if session.confirming() {
        return match key.code {
            KeyCode::Esc => Command::Cancel,
            KeyCode::Enter => Command::Accept,
            KeyCode::Left | KeyCode::Up => Command::Safer,
            KeyCode::Right | KeyCode::Down => Command::Riskier,
            _ => Command::Ignored,
        };
    }
    match key.code {
        KeyCode::Enter if !session.on_draft() => Command::Open,
        KeyCode::Esc if session.on_draft() => Command::Back,
        KeyCode::Down => Command::Down,
        KeyCode::Up => Command::Up,
        KeyCode::Char('k') if session.on_draft() => Command::Keep,
        KeyCode::Char('d') if session.on_draft() => Command::Drop,
        KeyCode::Char('K') if session.on_draft() => Command::KeepRest,
        KeyCode::Char('R') if session.in_diff() => Command::Reply,
        KeyCode::Char('X') if session.in_diff() => Command::ToggleThread,
        KeyCode::Char('G') if session.on_draft() => Command::RefreshThreads,
        KeyCode::Char('C') if session.on_draft() => Command::Compare,
        KeyCode::Char('V') if session.on_draft() => Command::Viewed,
        KeyCode::Char('O') if session.in_diff() => Command::OpenSource,
        KeyCode::Char(' ') if session.in_diff() => Command::Context,
        KeyCode::Char('e') if session.on_draft() => Command::Edit,
        KeyCode::Char('i') if session.on_draft() => Command::Include,
        KeyCode::Char('x') => Command::Discard,
        KeyCode::Char('H') => Command::History,
        KeyCode::Char('L') => Command::Activity,
        KeyCode::Char('o') => Command::OpenPr,
        KeyCode::Char('n') => Command::Rerun,
        KeyCode::Char('u') => Command::Unpublish,
        KeyCode::Char('y') => Command::Reconcile,
        KeyCode::Char('b') => Command::Abandon,
        KeyCode::Char('a') if session.on_draft() => Command::Approve,
        KeyCode::Char('r') if session.on_draft() => Command::Request,
        KeyCode::Char('c') if session.on_draft() => Command::Comment,
        _ => Command::Ignored,
    }
}
