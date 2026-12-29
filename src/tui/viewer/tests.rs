use super::*;
#[test]
fn a_replacement_aligns_on_one_row() {
    let file = File::parse(
        crate::diff::files("diff --git a/x b/x\n--- a/x\n+++ b/x\n@@ -1 +1 @@\n-old\n+new\n")
            .remove(0),
        None,
        &mut 0,
    );
    assert_eq!(arrange::pairs(&file.rows, true).count(), 2);
    assert_eq!(arrange::pairs(&file.rows, false).count(), 3);
}
#[test]
fn syntax_tokens_do_not_change_source_or_survive_plain_mode() {
    let syntax = Syntax::load();
    let mut painter = syntax.painter("src/lib.rs");
    let mut budget = 1024;
    let code = "fn amount() -> usize { 42 }";
    let rich = highlight::line(code, &mut painter, &mut budget);
    assert_eq!(rich.to_string(), code);
    assert!(rich.spans.len() > 1);
    let plain = highlight::line(code, &mut None, &mut budget);
    assert_eq!(plain.to_string(), code);
    assert!(plain.spans.iter().all(|s| s.style.fg.is_none()));
    let hostile = highlight::line("a\x1b\u{202E}\tb", &mut None, &mut budget);
    assert_eq!(hostile.to_string(), "a    b");
}

#[test]
fn paired_rows_preserve_uneven_replacements_and_hunk_boundaries() {
    let raw = "diff --git a/x b/x\n--- a/x\n+++ b/x\n@@ -4,2 +4 @@\n-a\n-b\n+c\n@@ -12 +11,2 @@\n-x\n+y\n+z\n";
    let file = File::parse(crate::diff::files(raw).remove(0), None, &mut 0);
    let rows: Vec<_> = arrange::pairs(&file.rows, true).collect();
    assert_eq!(rows.len(), 6);
    assert_eq!((rows[1].left, rows[1].right), (Some(1), Some(3)));
    assert_eq!((rows[2].left, rows[2].right), (Some(2), None));
    assert_eq!((rows[5].left, rows[5].right), (None, Some(7)));
}

#[test]
fn highlighting_stays_plain_after_a_skipped_line() {
    let syntax = Syntax::load();
    for (length, mut budget) in [(1501, 4096), (40, 32)] {
        let mut painter = syntax.painter("lib.rs");
        let opening = format!("/*{}", "a".repeat(length));
        let before = budget;
        highlight::line(&opening, &mut painter, &mut budget);
        let next = highlight::line("fn hidden() {}", &mut painter, &mut budget);
        assert_eq!(next.to_string(), "fn hidden() {}");
        assert!(next.spans.iter().all(|s| s.style.fg.is_none()));
        assert_eq!(budget, before);
    }
}
