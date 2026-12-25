use super::{open, sample, show};
use ratatui::crossterm::event::KeyCode::{self, Char, Enter, Tab};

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
