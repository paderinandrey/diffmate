use super::{draft, viewer};
use ratatui::crossterm::event::KeyCode::{Char, Down, End, Up};

#[test]
fn diff_search_uses_the_tree_selection_for_new_and_cached_queries() {
    let mut view = viewer(
        "diff --git a/a b/a\n--- a/a\n+++ b/a\n@@ -1,2 +1,2 @@\n first hit\n next hit\n\
         diff --git a/z b/z\n--- a/z\n+++ b/z\n@@ -1 +1 @@\n last hit\n",
    );
    let shown = draft();
    view.rebuild(&shown);
    let mut hits = view.query_hits("hit", view.query_place()).unwrap();
    view.reveal_hit(&shown, &hits);
    view.tree_key(Char('f'), &shown).unwrap();
    view.tree_key(End, &shown).unwrap();
    let fresh = view.query_hits("hit", view.query_place()).unwrap();
    assert_eq!(fresh.counter(), "3 of 3");
    hits.advance(&view, false);
    assert_eq!(hits.counter(), "3 of 3");
    hits.advance(&view, true);
    assert_eq!(hits.counter(), "2 of 3");
    view.reveal_hit(&shown, &fresh);
    assert_eq!((view.file, view.cursor), (1, 1));
    assert!(!view.in_tree());
}

#[test]
fn diff_search_follows_the_displayed_pairs_in_both_directions() {
    let mut view = viewer(
        "diff --git a/a b/a\n--- a/a\n+++ b/a\n@@ -1,2 +1,2 @@\n-old\n-old hit\n+new hit\n+new\n\
         diff --git a/z b/z\n--- a/z\n+++ b/z\n@@ -1 +1 @@\n last hit\n",
    );
    let shown = draft();
    view.paired = true;
    view.resize(&shown, 100);
    view.navigate(Down, &shown);
    let mut hits = view.query_hits("hit", view.query_place()).unwrap();
    view.reveal_hit(&shown, &hits);
    assert_eq!((view.file, view.cursor), (0, 2));
    hits.advance(&view, true);
    view.reveal_hit(&shown, &hits);
    assert_eq!((view.file, view.cursor), (0, 1));
    view.navigate(Down, &shown);
    hits.advance(&view, true);
    view.reveal_hit(&shown, &hits);
    assert_eq!((view.file, view.cursor), (0, 1));
    view.resize(&shown, 60);
    view.navigate(Down, &shown);
    hits.advance(&view, false);
    view.reveal_hit(&shown, &hits);
    assert_eq!((view.file, view.cursor), (0, 3));
}

#[test]
fn diff_search_projects_expanded_source_lines_and_gaps_onto_the_saved_patch() {
    let mut view = viewer(
        "diff --git a/a b/a\n--- a/a\n+++ b/a\n@@ -3,2 +3,2 @@\n first hit\n-second hit\n+new\n@@ -7 +7 @@\n third hit\n",
    );
    let shown = draft();
    view.rebuild(&shown);
    let mut hits = view.query_hits("hit", view.query_place()).unwrap();
    view.reveal_hit(&shown, &hits);
    hits.advance(&view, false);
    view.reveal_hit(&shown, &hits);
    assert_eq!(hits.counter(), "2 of 3");
    view.expanded = viewer(
        "diff --git a/a b/a\n--- a/a\n+++ b/a\n@@ -1,7 +1,7 @@\n extra hit\n before\n first hit\n-second hit\n+new\n between\n gap\n third hit\n",
    ).files.pop();
    view.rebuild(&shown);
    view.select(4);
    hits.advance(&view, false);
    assert_eq!(hits.counter(), "3 of 3");
    hits.advance(&view, true);
    assert_eq!(hits.counter(), "1 of 3");
    view.select(7);
    view.navigate(Up, &shown);
    hits.advance(&view, true);
    assert_eq!(hits.counter(), "2 of 3");
    let fresh = view.query_hits("hit", view.query_place()).unwrap();
    view.reveal_hit(&shown, &fresh);
    assert_eq!(fresh.counter(), "3 of 3");
    assert!(view.expanded.is_none());
    assert_eq!(view.cursor, 5);
}
