# Phase 13: Search within diffs - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-12-25
**Phase:** 13-Search within diffs
**Areas discussed:** Query scope, Match text, Moving between matches, Hidden text

---

## Query scope

| Option | Description | Selected |
|--------|-------------|----------|
| All changed files | One query searches every changed file. A match in another file opens that file | ✓ |
| Current file | The query does not look at other files | |
| Current, then widen | Start in the current file. A separate action widens to the whole PR | |

**User's choice:** All changed files
**Notes:** The owner accepted that a match in another file opens that file.

| Option | Description | Selected |
|--------|-------------|----------|
| Saved patch | Search this draft's saved patch. A stale draft does not silently search the new head | ✓ |
| Saved patch, with a note | Same patch, but say when the head has moved | |
| Current head | Search the current PR head even when the draft reviewed another commit | |

**User's choice:** Saved patch
**Notes:** Comparing revisions after a push stayed out of this phase.

| Option | Description | Selected |
|--------|-------------|----------|
| After the cursor | Start after the cursor, then the other files in tree order, then wrap | ✓ |
| Top | Always start at the first file and first line | |
| Current, then top | Finish the current file, then start at the first file, without wrapping through files already passed | |

**User's choice:** After the cursor

| Option | Description | Selected |
|--------|-------------|----------|
| Folded folders included | A folded folder or a closed tree does not hide files | ✓ |
| Expanded folders only | Search only files in expanded folders | |
| Current folder | Search only the current folder | |

**User's choice:** Folded folders included

---

## Match text

| Option | Description | Selected |
|--------|-------------|----------|
| Patch and paths | Patch lines and the file path. A path match opens the file at the first line. Findings and GitHub comments are not searched | ✓ |
| Patch only | Patch lines only | |
| Patch, paths, and notes | Also finding text and GitHub comment bodies. A note match selects that note | |

**User's choice:** Patch and paths

| Option | Description | Selected |
|--------|-------------|----------|
| ASCII case-folded substring | Literal substring, ASCII case folded, no regular expression. Same rule as queue `/` | ✓ |
| Case-sensitive substring | Literal substring, case matters | |
| Regular expression | Invalid pattern is an error, not an empty result | |

**User's choice:** ASCII case-folded substring

| Option | Description | Selected |
|--------|-------------|----------|
| Added, removed, and hunk context | A removed line is a match. Space-expanded lines were left for the hidden-text area | ✓ |
| Changed lines only | Added and removed lines. Hunk context is not searched | |
| Added only | Removed lines and hunk context are not matches | |

**User's choice:** Added, removed, and hunk context

| Option | Description | Selected |
|--------|-------------|----------|
| Both paths | Old and new paths. The arrow in the label is not searched. One path match per file. Opens at the first line | ✓ |
| Displayed name | Only the path shown as the file name. A rename's old path is not searched | |
| Full label | The whole `old -> new` label. A query of `->` matches | |

**User's choice:** Both paths

| Option | Description | Selected |
|--------|-------------|----------|
| Lines and hunk headers | Line text and `@@` headers. A header match lands on that row. Gutters and numbers are not searched | ✓ |
| Code lines only | Hunk headers are not matches | |
| Rendered row | Everything drawn on the row, including prefix and number | |

**User's choice:** Lines and hunk headers

| Option | Description | Selected |
|--------|-------------|----------|
| ASCII only | Fold case for ASCII only, as queue search does. Other letters compare as written | ✓ |
| Unicode fold | Full Unicode case-folding | |
| Case-sensitive | Case matters for ASCII too. This would undo the earlier case-folding choice | |

**User's choice:** ASCII only

---

## Moving between matches

| Option | Description | Selected |
|--------|-------------|----------|
| `n`/`N` in place | Query line, then `n`/`N`. A counter such as `3 of 40`. No result list | ✓ |
| Result list | A list like queue `/`. Enter opens the selected row | |
| Both | In-place `n`/`N` and a list of the same matches | |

**User's choice:** `n`/`N` in place

| Option | Description | Selected |
|--------|-------------|----------|
| Enter | Enter jumps to the first match after the cursor from when `/` was pressed. The cursor does not move before Enter | ✓ |
| Each keystroke | Jump on every character, anchored where `/` was pressed. Enter only closes the line | |
| After a pause | Jump after a short typing pause. Enter jumps immediately | |

**User's choice:** Enter

| Option | Description | Selected |
|--------|-------------|----------|
| One per line | A repeat on the same line is not another stop. A hunk header is a line | ✓ |
| Each occurrence | `n` stays on the line until each occurrence has been visited | |
| One per file | The first match in the file, then `n` moves to the next file | |

**User's choice:** One per line

| Option | Description | Selected |
|--------|-------------|----------|
| Stay | No match: cursor stays, query line stays, show `No matches`. Esc closes only the query line | ✓ |
| Close | No match: close the line and leave the message in the status. Esc leaves the diff as it does today | |
| Clear | No match: clear the query, do not move, show no message | |

**User's choice:** Stay

| Option | Description | Selected |
|--------|-------------|----------|
| Close and remember | Successful Enter closes the line, stays on the match, and remembers the query. `n`/`N` work until a new `/` or the diff closes. Closing the diff forgets the query | ✓ |
| Keep open | The line stays open. Typing changes the query and waits for Enter again | |
| Once | Close the line and forget the query. `n`/`N` do nothing until a new `/` | |

**User's choice:** Close and remember

| Option | Description | Selected |
|--------|-------------|----------|
| Stable order | Tree order from the top. The first jump may be `17 of 40`. `n` and `N` wrap | ✓ |
| Rebased | The current match is always `1 of 40`. `n` still wraps | |
| Stop at the ends | Same stable list, but `n` and `N` do not wrap | |

**User's choice:** Stable order

| Option | Description | Selected |
|--------|-------------|----------|
| Current cursor | `n`/`N` move from where the cursor is now. The counter shows that match's stable number | ✓ |
| Last search hit | Arrows do not change the list position. `n` still advances from the last search hit | |

**User's choice:** Current cursor

| Option | Description | Selected |
|--------|-------------|----------|
| Whole draft | `/` from findings, code, and the file tree. A hit shows the line in the diff. No diff keeps the current notice and does not search | ✓ |
| Code or tree | Not from findings | |
| Code only | Not from the tree or findings | |

**User's choice:** Whole draft

| Option | Description | Selected |
|--------|-------------|----------|
| No-op | Empty Enter does not search and does not move the cursor. The query line stays. This is not `No matches` | ✓ |
| Close | Close the query line and do not search | |
| Every line | Treat every patch line as a match | |

**User's choice:** No-op

---

## Hidden text

| Option | Description | Selected |
|--------|-------------|----------|
| Saved patch only | Do not search Space-expanded lines, even when Space is open | ✓ |
| Open expansion | Search expanded lines only in the file whose context is open | |
| Expand all | Search loads context for every file even when Space was not pressed | |

**User's choice:** Saved patch only

| Option | Description | Selected |
|--------|-------------|----------|
| Display ignored | Scroll, `v`, folded comments, `g`, and filters do not change the match list. Side-by-side does not double a line | ✓ |
| Viewport | Search only lines currently on screen | |
| Filters hide files | An active `F` filter hides files with no matching notes | |

**User's choice:** Display ignored

| Option | Description | Selected |
|--------|-------------|----------|
| Same query from the tree | `/` opens the same query. A match closes the tree and shows the line. Scope stays the whole saved patch | ✓ |
| Diff only | `/` from the tree does not open a query | |
| Paths from the tree | The tree searches paths only. Patch lines are searched from the diff | |

**User's choice:** Same query from the tree

| Option | Description | Selected |
|--------|-------------|----------|
| Saved-patch line | Close Space, scroll vertically, and scroll to the first match on the line. Do not toggle `v` | ✓ |
| Keep expansion | Leave Space open and only scroll to the line | |
| Vertical only | Scroll the line into view. Do not move horizontal scroll and do not close Space | |

**User's choice:** Saved-patch line

| Option | Description | Selected |
|--------|-------------|----------|
| Not searched | `No text changes`, help, status, and the query line are not matches. An empty path is not a match | ✓ |
| Placeholder | Search the `No text changes` label as a path | |
| Status | Search status messages | |

**User's choice:** Not searched

---

## Claude's Discretion

None. The owner selected an option for every question.

## Deferred Ideas

- Mark files as viewed, and compare revisions after a push, remain the rest of v1.3.
- Result lists, note-text search, regular expressions, Unicode case-folding, Space-expanded lines, and searching a newer head were offered and not selected.
