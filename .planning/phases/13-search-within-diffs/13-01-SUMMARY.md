---
phase: 13-search-within-diffs
plan: 01
subsystem: ui
tags: [ratatui, diff, search]
requires:
  - phase: 12.3-github-read-retries
    provides: the saved patch and diff viewer this search reads
provides:
  - in-place search of the open draft's saved patch
affects: [viewed files, revision comparison]
requirements-completed: [D-01, D-02, D-03, D-04, D-05, D-06, D-07, D-08, D-09, D-10, D-11, D-12, D-13, D-14, D-15, D-16]
key-files:
  created:
    - src/tui/diff_search.rs
    - src/tui/diff_query.rs
    - src/tui/viewer/search.rs
    - src/tui/viewer/hits.rs
  modified:
    - src/tui/model/navigation.rs
    - src/tui/keys.rs
    - src/tui/panel/help.rs
tech-stack:
  added: []
  patterns:
    - "Diff search is a separate prompt from Session.search"
key-decisions:
  - "An open diff prompt is a search mode, so q types into the query instead of quitting"
patterns-established:
  - "Hits come from Viewer.files in tree path order, never from expanded context"
duration: 90min
completed: 2026-12-25
status: complete
coverage:
  - id: D1
    description: A query jumps across the saved patch and wraps with n
    requirement: D-01
    verification:
      - kind: integration
        ref: src/tui/tests/diff/search.rs#diff_search_jumps_across_saved_patch
        status: pass
    human_judgment: false
  - id: D2
    description: Matches are patch text, hunk headers, and both paths, not notes or chrome
    requirement: D-04
    verification:
      - kind: integration
        ref: src/tui/tests/diff/search.rs#diff_search_matches_saved_patch_only_in_the_draft
        status: pass
      - kind: unit
        ref: src/tui/viewer/search_tests.rs#diff_search_matches_saved_patch_only
        status: pass
    human_judgment: false
  - id: D3
    description: The prompt stays on an empty query and a miss, and q does not quit while it is open
    requirement: D-07
    verification:
      - kind: integration
        ref: src/tui/tests/diff/search_prompt.rs#diff_search_prompt_stays_on_empty_and_miss
        status: pass
    human_judgment: false
---

# Phase 13: Search within diffs Summary

**In-place search of the open draft's saved patch, with `n`/`N` and no result list**

## Performance

- **Duration:** 90 min
- **Started:** 2026-12-25T17:00:00Z
- **Completed:** 2026-12-25T18:35:00Z
- **Tasks:** 3
- **Files modified:** 14

## Accomplishments

- `/` on the draft searches every file of the saved patch and jumps to each match.
- Queue `/` still searches by repository or PR number.
- Space-expanded lines, findings, and GitHub comments are not matches.

## Task Commits

1. **Task 1-3: Jump, corpus, and prompt** - `a068aab` and `e1025d6` (feat)

The three tasks share one prompt type, so they landed in two commits rather than three.

## Files Created/Modified

- `src/tui/diff_search.rs` - prompt state, separate from `Session.search`
- `src/tui/diff_query.rs` - Enter, `n`, and `N`
- `src/tui/viewer/search.rs` - hit landing on the saved patch
- `src/tui/viewer/hits.rs` - tree order and ASCII case-folded matching
- `src/tui/panel/help.rs` - Diff help line for `/`

## Decisions Made

An open diff prompt must accept `q`. Otherwise a query containing that letter quits the app before Enter.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] `q` quit while the prompt was open**
- **Found during:** Task 3 (Keep the prompt and the other keys)
- **Issue:** `WaitingKeys::Commands` treats `q` as quit before the prompt sees the key
- **Fix:** An open diff prompt uses the same search mode as queue `/`, and the prompt handles keys before the quit check
- **Files modified:** `src/tui/keys.rs`, `src/tui/model/navigation.rs`
- **Verification:** `diff_search_matches_saved_patch_only_in_the_draft` types `Check quantity` and shows `No matches`
- **Committed in:** `e1025d6`

**Total deviations:** 1 auto-fixed (1 bug)
**Impact on plan:** Required for any query containing `q`. No new behavior beyond the locked decisions.

## Issues Encountered

None.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

Search stays on the saved patch. Viewed files and revision comparison are still later v1.3 items. SPEC.md was not edited.

## Self-Check: PASSED

- `src/tui/diff_search.rs`, `src/tui/diff_query.rs`, `src/tui/viewer/search.rs`, and `src/tui/viewer/hits.rs` exist.
- Commits `a068aab` and `e1025d6` are on this branch.
- Plan verify commands passed: jump, corpus, and prompt filters, including the queue search and thread-shortcut regressions.
- The pre-commit hook also ran `mise run test` on the module commit.

---

*Phase: 13-search-within-diffs*
*Completed: 2026-12-25*
