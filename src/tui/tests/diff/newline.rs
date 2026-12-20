use super::{Char, Enter, Tab, open, seed, show};

#[tokio::test]
async fn missing_newlines_show_the_affected_side_in_both_layouts() {
    let (_tmp, store) = open().await;
    seed(&store, 1).await;
    let marker = "\\ No newline at end of file\n";
    for (old, new, side) in [
        (marker, "", "LEFT"),
        ("", marker, "RIGHT"),
        (marker, marker, "BOTH"),
    ] {
        let patch = format!(
            "diff --git a/src/a.rs b/src/a.rs\n--- a/src/a.rs\n+++ b/src/a.rs\n@@ -4 +4 @@\n-x\n{old}+x\n{new}"
        );
        store
            .call(move |db| db.execute("UPDATE drafts SET review_patch=?1", [patch.as_bytes()]))
            .await
            .unwrap();
        let unified = show(&store, &[Enter, Tab], 98).await;
        assert_eq!(
            unified.contains("LEFT  \\ No newline"),
            !old.is_empty(),
            "{unified}"
        );
        assert_eq!(
            unified.contains("RIGHT  \\ No newline"),
            !new.is_empty(),
            "{unified}"
        );
        let paired = show(&store, &[Enter, Tab, Char('v')], 98).await;
        assert!(
            paired.contains(&format!("{side}  \\ No newline at end of file")),
            "{paired}"
        );
        assert!(paired.contains("AI RIGHT"), "{paired}");
        assert!(
            paired
                .lines()
                .any(|row| row.contains("- x") && row.contains("+ x"))
        );
    }
}
