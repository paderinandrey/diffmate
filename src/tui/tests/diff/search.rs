use super::{open, sample, show};
use ratatui::crossterm::event::KeyCode::{self, Char, Enter, Home, Tab};

fn typed(prefix: &[KeyCode], text: &str) -> Vec<KeyCode> {
    let mut keys = prefix.to_vec();
    keys.push(Char('/'));
    keys.extend(text.chars().map(Char));
    keys.push(Enter);
    keys
}

#[tokio::test]
async fn diff_search_jumps_across_saved_patch() {
    let (_dir, store) = open().await;
    sample(&store).await;
    let landed = show(&store, &typed(&[Enter], "old_price"), 100).await;
    assert!(
        landed
            .lines()
            .any(|line| line.contains('>') && line.contains("old_price")),
        "{landed}"
    );
    assert!(landed.contains("1 of 1"), "{landed}");
    let mut keys = typed(&[Enter], "old_price");
    keys.extend(typed(&[], "e"));
    keys.push(Char('n'));
    let wrapped = show(&store, &keys, 100).await;
    assert!(wrapped.contains("n.txt"), "{wrapped}");
    assert!(
        wrapped
            .lines()
            .any(|line| line.contains('>') && line.contains("econd file")),
        "{wrapped}"
    );
    keys.push(Char('N'));
    let previous = show(&store, &keys, 100).await;
    assert!(
        previous
            .lines()
            .any(|line| line.contains('>') && line.contains("ew_price")),
        "{previous}"
    );
}

#[tokio::test]
async fn diff_search_treats_inline_notes_as_after_their_source_line() {
    let (_dir, store) = open().await;
    sample(&store).await;
    for (direction, expected) in [('N', "2 of 2"), ('n', "1 of 2")] {
        let mut keys = typed(&[Enter, Tab, Home], "price");
        keys.extend([Char('n'), KeyCode::Down, Char(direction)]);
        let text = show(&store, &keys, 100).await;
        assert!(text.contains(expected), "{text}");
    }
}

#[tokio::test]
async fn diff_search_scrolls_unicode_code_and_long_hunk_headers_to_the_first_match() {
    let (_dir, store) = open().await;
    sample(&store).await;
    let prefix = "é界e\u{301}".repeat(40);
    let patch = super::PATCH
        .replace("+3,3 @@", &format!("+3,3 @@ {prefix}target_header"))
        .replace("    old_price();", &format!("{prefix}target_body()"));
    store
        .call(move |db| db.execute("UPDATE drafts SET review_patch=?1", [patch.as_bytes()]))
        .await
        .unwrap();

    let mut keys = typed(&[Enter, Tab, Char('v'), Home], "TARGET");
    let body = show(&store, &keys, 100).await;
    assert!(body.contains("- target_body()"), "{body}");
    assert!(body.contains("2 of 2"), "{body}");
    keys.push(Char('n'));
    let header = show(&store, &keys, 100).await;
    assert!(
        header.contains("target_header") && header.contains("1 of 2"),
        "{header}"
    );
    keys.push(Char('N'));
    let back = show(&store, &keys, 100).await;
    assert!(
        back.contains("- target_body()") && back.contains("2 of 2"),
        "{back}"
    );
}

#[tokio::test]
async fn diff_search_new_prompt_replaces_the_previous_hits() {
    let (_dir, store) = open().await;
    sample(&store).await;
    let mut keys = typed(&[Enter], "price");
    keys.extend(typed(&[], "second"));
    keys.push(Char('N'));
    let text = show(&store, &keys, 100).await;
    assert!(
        text.contains("1 of 1") && text.contains("+ second file"),
        "{text}"
    );
}

#[tokio::test]
async fn diff_search_matches_saved_patch_only_in_the_draft() {
    let (_dir, store) = open().await;
    sample(&store).await;
    let price = show(&store, &typed(&[Enter], "Price"), 100).await;
    assert!(price.contains("1 of 2"), "{price}");
    assert!(
        price
            .lines()
            .any(|line| line.contains('>') && line.contains("price();")),
        "{price}"
    );
    let path = show(&store, &typed(&[Enter], "src/old"), 100).await;
    assert!(path.contains("@@") && path.contains("1 of 1"), "{path}");
    assert!(
        !path
            .lines()
            .any(|line| line.contains('>') && line.contains("old_price")),
        "{path}"
    );
    for query in [
        "->",
        "Check quantity",
        "Please check rounding",
        "No text changes",
    ] {
        let text = show(&store, &typed(&[Enter], query), 100).await;
        assert!(text.contains("No matches"), "{query} in {text}");
    }
    let unified = show(&store, &typed(&[Enter, Tab], "old_price"), 100).await;
    let split = show(&store, &typed(&[Enter, Tab, Char('v')], "old_price"), 100).await;
    let filtered = show(
        &store,
        &typed(&[Enter, Char('F'), Char(' '), Enter], "old_price"),
        100,
    )
    .await;
    assert!(
        unified.contains("1 of 1") && split.contains("1 of 1") && filtered.contains("1 of 1"),
        "{unified}\n{split}\n{filtered}"
    );
}
