use super::{open, seed, show};
use ratatui::crossterm::event::KeyCode::{Char, End, Enter, PageDown, PageUp, Tab};
use std::fmt::Write;

#[tokio::test]
async fn paths_without_text_hunks_are_nested_and_selectable() {
    let (_dir, store) = open().await;
    seed(&store, 1).await;
    let patch = "diff --git a/icons/ui/icon 2.png b/icons/ui/icon 2.png\nBinary files a/icons/ui/icon 2.png and b/icons/ui/icon 2.png differ\ndiff --git a/src/x b/src/y\nsimilarity index 100%\nrename from src/x\nrename to src/y\n";
    store
        .call(move |db| db.execute("UPDATE drafts SET review_patch=?1", [patch.as_bytes()]))
        .await
        .unwrap();
    let tree = show(&store, &[Enter, Char('f')], 82).await;
    for item in ["icons/", "ui/", "icon 2.png", "src/"] {
        assert!(tree.contains(item), "{tree}");
    }
    let selected = show(&store, &[Enter, Char('f'), End, Enter], 82).await;
    assert!(
        selected.contains("src/x -> src/y") && selected.contains("No text hunks"),
        "{selected}"
    );
}

#[tokio::test]
async fn no_patch_and_empty_patch_show_distinct_notices() {
    let (_dir, store) = open().await;
    seed(&store, 1).await;
    assert!(
        show(&store, &[Enter, Char('f')], 90)
            .await
            .contains("Diff unavailable")
    );
    store
        .call(|db| db.execute("UPDATE drafts SET review_patch=X''", []))
        .await
        .unwrap();
    let empty = show(&store, &[Enter, Tab, Char('f')], 90).await;
    assert!(empty.contains("No files in the saved patch"), "{empty}");
}

#[tokio::test]
async fn tree_scrolls_to_the_selection_on_a_small_screen() {
    let (_dir, store) = open().await;
    seed(&store, 1).await;
    let mut patch = String::new();
    for n in 0..55 {
        writeln!(
            patch,
            "diff --git a/lib/{n:02} b/lib/{n:02}\nold mode 100644\nnew mode 100755"
        )
        .unwrap();
    }
    store
        .call(move |db| db.execute("UPDATE drafts SET review_patch=?1", [patch.as_bytes()]))
        .await
        .unwrap();
    let text = show(
        &store,
        &[Enter, Char('f'), PageDown, PageDown, PageUp, End, Enter],
        40,
    )
    .await;
    assert!(text.contains("lib/54"), "{text}");
}

#[tokio::test]
async fn outdated_threads_outside_the_patch_stay_detached_on_jump() {
    let (_dir, store) = open().await;
    super::sample(&store).await;
    store.call(|db| db.execute("UPDATE drafts SET review_threads=json_set(review_threads,'$.items[1].resolved',json('false'),'$.items[1].path','gone.txt')", [])).await.unwrap();
    let tree = show(&store, &[Enter, Char('f')], 125).await;
    assert!(tree.contains("1 open outside patch"), "{tree}");
    let text = show(&store, &[Enter, Tab, Char('.'), Char('T')], 84).await;
    assert!(
        text.lines()
            .any(|s| s.contains('>') && s.contains("outdated") && s.contains("gone.txt")),
        "{text}"
    );
}
