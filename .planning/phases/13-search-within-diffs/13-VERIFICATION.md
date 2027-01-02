---
phase: 13-search-within-diffs
verified: 2027-01-02T12:00:04Z
status: passed
score: 16/16 must-haves verified
behavior_unverified: 0
overrides_applied: 0
covered_files:
  - .planning/phases/13-search-within-diffs/13-01-PLAN.md
  - .planning/phases/13-search-within-diffs/13-01-SUMMARY.md
  - .planning/phases/13-search-within-diffs/13-CONTEXT.md
  - .planning/phases/13-search-within-diffs/13-UAT.md
  - src/tui.rs
  - src/tui/compare.rs
  - src/tui/diff_query.rs
  - src/tui/diff_search.rs
  - src/tui/draw.rs
  - src/tui/input.rs
  - src/tui/keys.rs
  - src/tui/model.rs
  - src/tui/model/code.rs
  - src/tui/model/navigation.rs
  - src/tui/panel/comparison.rs
  - src/tui/panel/help.rs
  - src/tui/search.rs
  - src/tui/tests/diff.rs
  - src/tui/tests/diff/comparison.rs
  - src/tui/tests/diff/search.rs
  - src/tui/tests/diff/search_prompt.rs
  - src/tui/tests/diff/viewed.rs
  - src/tui/tests/navigation.rs
  - src/tui/tests/stale_key.rs
  - src/tui/viewer.rs
  - src/tui/viewer/file.rs
  - src/tui/viewer/hits.rs
  - src/tui/viewer/movement.rs
  - src/tui/viewer/place.rs
  - src/tui/viewer/search.rs
  - src/tui/viewer/search_cursor_tests.rs
  - src/tui/viewer/search_tests.rs
  - src/tui/viewer/tree/keys.rs
covered_digest: "v4:sha256:305b848738043750fa3617f6df27dd74956fca69c72a0a9b8358a800cf834f1d"
---

# Phase 13: Search within diffs

**Goal:** Search the saved patch of the open draft across every changed file and jump to each match.

The [plan](13-01-PLAN.md) implements the [16 search decisions](13-CONTEXT.md). Viewed files and repeat-review comparison were checked alongside search in [acceptance tests 5–7](13-UAT.md), not added to the phase requirements.

## Observable truths

| Decision | Result | Evidence |
| --- | --- | --- |
| D-01 | Verified | On fixture PR #4, `refund_total` missed on the open draft after a push and matched once in the next draft. |
| D-02 | Verified | On PR #4 the first jump landed after the cursor in `discounts.py`. `diff_search_steps_from_manual_moves_and_wraps_in_tree_order` checks tree order rather than patch order. |
| D-03 | Verified | With `sub/` folded in the terminal, `/HIDDEN_VALUE` opened `sub/code.rs`. The same file set is searched with the tree closed. |
| D-04 | Verified | `diff_search_matches_saved_patch_only_in_the_draft` and `diff_search_keeps_path_header_and_paired_hits_distinct` cover renamed paths, headers and both sides. The manual-move test finds unchanged context. |
| D-05 | Verified | Finding and thread bodies, the rename arrow and `No text changes` missed. `query_hits` reads paths and source spans, not rendered rows or gutters. |
| D-06 | Verified | `Price` matched `old_price`; `istanbul` did not match `İstanbul`. The literal query `.*` returned `No matches` in the terminal. |
| D-07 | Verified | Empty Enter left the prompt open without moving the selection or showing a miss. |
| D-08 | Verified | Searches started from findings, code and the tree on PR #4. Queue search and the missing-patch notice passed their separate tests. |
| D-09 | Verified | Typing kept the folded tree on screen. Enter opened the hit. `diff_search_uses_the_tree_selection_for_new_and_cached_queries` checks the starting position. |
| D-10 | Verified | `hidden_value hidden_value` gave `1 of 1`. The paired-hit test counts one path, one header and two matching source lines. |
| D-11 | Verified | `diff_search_prompt_stays_on_empty_and_miss` and the live `qualifying` miss kept the prompt and selection. Esc closed only the prompt. |
| D-12 | Verified | Manual moves change the starting point for `n` and `N`. A new query replaces old hits. Closing or replacing the draft clears them, as covered by the prompt lifecycle and comparison tests. |
| D-13 | Verified | On PR #4, `_TOTAL` visited `2 of 3`, `3 of 3`, `1 of 3`, then `3 of 3` with `N`. |
| D-14 | Verified | `ONLY-EXPANDED` did not match. `diff_search_projects_expanded_source_lines_and_gaps_onto_the_saved_patch` checks cursor placement and closing expanded context. |
| D-15 | Verified | Tests preserve totals across filters and layouts. Toggling threads and changing layout in the terminal kept three hits. Comment folding affects display entries, not the saved source rows. |
| D-16 | Verified | `diff_search_scrolls_unicode_code_and_long_hunk_headers_to_the_first_match` checks horizontal landing. Viewer tests check that landing closes the tree and expansion, retains the layout and resets path hits to column zero. |

## Search path and checks

Draft navigation routes keys to `diff_query_key`. `jump_diff_query` searches the viewer's saved files. `QueryHits::advance` steps through cached hits or seeks from the current cursor. `Viewer::reveal_hit` selects the source row and its display column. Queue search remains separate.

At `a57fa90`, 32 targeted tests passed (nextest run `bdc81416-fd0a-4fb6-b0a7-3a6ec3396cb3`). The selection covered diff search, queue and thread navigation, viewed files, comparisons and stale input. The terminal checks used isolated data. [Acceptance](13-UAT.md) passed 7/7 with no outstanding gaps.

The [v1.4 recheck](../../v1.4-MILESTONE-AUDIT.md) passed 47 targeted tests (nextest run `912e2e49-be8c-49f6-a0e0-4281c8b712e4`). In an isolated terminal, `V` buffered after Enter, `n` or `N` left both files unmarked. Retrying after redraw marked only the displayed file. The comparison showed the prior decision on Remaining rows without changing the current decision.
