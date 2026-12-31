---
status: complete
phase: 13-search-within-diffs
source: [13-01-SUMMARY.md]
started: 2026-12-30T23:16:00Z
updated: 2026-12-31T02:23:15Z
---

## Current Test

[testing complete]

## Tests

### 1. Search across the saved patch
expected: A query jumps across the saved patch and wraps with `n`.
result: pass
source: automated
coverage_id: D1
verification: `diff_search_jumps_across_saved_patch`

### 2. Match only saved patch text
expected: Match saved code, hunk headers and both paths, excluding notes and UI text.
result: pass
source: automated
coverage_id: D2
verification: `diff_search_matches_saved_patch_only_in_the_draft`, `diff_search_matches_saved_patch_only`

### 3. Empty queries and misses
expected: The prompt stays open on empty input or a miss. Typing `q` does not quit.
result: pass
source: automated
coverage_id: D3
verification: `diff_search_prompt_stays_on_empty_and_miss`

### 4. Search a real draft after a push
expected: The open draft searches its own saved patch, not an unreviewed head.
result: pass
source: automated
verification: In the release TUI, `_TOTAL` cycled through three files in both directions. Searching for `qualifying` from a finding returned `No matches`. `refund_total` missed on the first draft after the push and matched once on the second.

### 5. Carry viewed marks across reviews
expected: Marks follow identical file patches even when a new file changes their order.
result: pass
source: automated
verification: Marked all three files with `V`. The second tree showed `2 viewed` out of four. Only `baskets.py` and `shipping.py` retained their marks.

### 6. Compare code and findings without publishing
expected: Only evidence of a fix moves a finding to Fixed. A continuing finding needs a new decision.
result: pass
source: automated
verification: `C` showed New (returns), Remaining (basket), Fixed (discount changed from addition to subtraction), Uncertain (dropped shipping issue, unchanged code). Tab showed only discounts.py and returns.py. Both current findings stayed undecided. SQLite had no publications. GitHub reported zero reviews and zero review threads.

### 7. Accept the repeat review and the corrected input notice
expected: A key captured before navigation finishes must not act on a different file or report a draft change that did not happen.
result: pass
verification: The owner accepted the repeat review on fixture PR #4 (`ab478ab` to `5e04b8f`) after the input fix in `a57fa90`. In the terminal, both `Up V` and `Up Up` ignored the second key with `Key ignored. Check the selection and try again.` Retrying `V` after redraw marked the selected file. A real draft replacement or concurrent edit still triggers the draft warning in the regression tests.

## Summary

total: 7
passed: 7
issues: 0
pending: 0
skipped: 0
blocked: 0

## Observations

- [Fixture PR #4](https://github.com/paderinandrey/diffmate-fixtures/pull/4) remained a draft. Release build `7d9db3f` ran in an isolated home with watch off. The Grok attempt hit its weekly quota before creating a draft. The owner authorized two Codex reviews for this fixture only. The temporary permission was removed after both succeeded.
- The first run exposed a misleading `the open draft changed` message on fast navigation. Test 7 covers the fix on the saved second draft without another model call. The 199 TUI tests passed after the fix.

## Gaps

None.
