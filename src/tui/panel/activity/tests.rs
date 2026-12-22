use super::Feed;
use crate::procenv::InheritedEnv;
use crate::store::activity::{Event, Kind, Snapshot};
use crate::tui::style::Skin;
use ratatui::crossterm::event::KeyCode::{self, Down, End, Home, PageDown, PageUp};

fn snapshot(ids: &[i64]) -> Snapshot {
    Snapshot {
        events: ids
            .iter()
            .map(|&id| Event {
                id,
                at: 0,
                kind: Kind::Ready,
                label: format!("o/r#{id}"),
                origin: None,
                reviewer: None,
                detail: "Ready".into(),
            })
            .collect(),
        ..Snapshot::default()
    }
}

fn feed() -> Feed {
    Feed {
        snapshot: snapshot(&[4, 3, 2, 1]),
        skip: 0,
        first: 0,
        skin: Skin::new(
            crate::config::Appearance::default(),
            &InheritedEnv::from_pairs(Vec::new()),
        ),
    }
}

#[test]
fn live_inserts_only_move_the_view_while_following() {
    let mut view = feed();
    view.update(snapshot(&[5, 4, 3, 2]));
    assert_eq!(view.snapshot.events[view.first].id, 5);
    view.scroll(Down, 100, 6);
    view.update(snapshot(&[6, 5, 4, 3]));
    assert_eq!(view.snapshot.events[view.first].id, 5);
    assert_eq!(view.skip, 1);
    view.scroll(End, 100, 6);
    view.update(snapshot(&[10, 9, 8, 7]));
    assert_eq!(view.snapshot.events[view.first].id, 7);
    view.scroll(Home, 100, 6);
    assert_eq!((view.first, view.skip), (0, 0));
}

#[test]
fn page_and_arrow_keys_reach_wrapped_rows_after_resize() {
    let mut view = feed();
    view.scroll(PageDown, 24, 7);
    assert!(view.first > 0);
    view.scroll(PageUp, 24, 7);
    assert_eq!((view.first, view.skip), (0, 0));
    view.scroll(KeyCode::Char('j'), 1, 2);
    view.scroll(KeyCode::Char('k'), 100, 6);
    assert_eq!((view.first, view.skip), (0, 0));
}
