# Phase 13: Search within diffs - Context

**Gathered:** 2026-12-25
**Status:** Ready for planning

<domain>
## Phase Boundary

Search the saved patch of the open draft. One query covers every changed file. The owner jumps from match to match without a result list.

This phase does not mark files viewed, compare a draft with a newer head, or search findings and GitHub comments.

SPEC.md has no diff-search section. These decisions govern this phase until the owner updates SPEC.md. SPEC.md still wins where it already speaks.

</domain>

<decisions>
## Implementation Decisions

### Query scope
- **D-01:** One query searches every file in the saved patch of this draft. A match in another file opens that file. A newer PR head is not searched.
- **D-02:** The first pass starts after the cursor in the current file, continues through the remaining files in tree order, then wraps back to the cursor.
- **D-03:** A folded folder or a closed file tree does not hide files from the query.

### Match text
- **D-04:** A match is the text of an added line, a removed line, a hunk-context line, a hunk header, or either path of the file. A path match is one stop per file even when both the old and new paths match, and it opens the file at the first line. A header match lands on that header row.
- **D-05:** Findings, GitHub comment bodies, gutters, line numbers, `+`/`-` prefixes, and interface strings are not matches. That includes `No text changes`, help, status, and the query line. An empty path is not a match.
- **D-06:** Comparison is a literal substring. Only ASCII case is folded, as in queue search (`to_ascii_lowercase`). Letters outside ASCII compare as written. There is no regular expression.
- **D-07:** Enter on an empty query does not search and does not move the cursor. The query line stays. This is not `No matches`.

### Moving between matches
- **D-08:** `/` opens the query line from findings, from code, and from the file tree. `/` on the queue still searches by repository or PR number. If the draft has no diff, the existing unavailable notice stays and search does not start.
- **D-09:** The cursor does not move while typing. Enter jumps to the first match after the cursor from the moment `/` was pressed, then closes the query line and remembers the query.
- **D-10:** One stop per matching line. A second occurrence on the same line is not another stop. A hunk header counts as a line.
- **D-11:** If nothing matches, the cursor stays, the query line stays, and the owner sees `No matches`. Esc while the query line is open closes only that line. It does not move the cursor or leave the diff.
- **D-12:** After a successful Enter, `n` and `N` walk the remembered query until a new `/` or until the diff closes. Closing the diff forgets the query. `n` and `N` move from the current cursor, not from a remembered index. With no remembered query they keep today's diff behavior.
- **D-13:** Matches are ordered from the top of the patch in tree order. The first jump may be `17 of 40`. `n` on the last match goes to the first. `N` on the first match goes to the last.

### Hidden text
- **D-14:** The query sees only the saved patch, including when Space has expanded context. Lines loaded by Space are not matches.
- **D-15:** Scroll position, side-by-side layout, folded comments, the `g` thread toggle, and review filters do not add or remove matches. Side-by-side does not count a line twice.
- **D-16:** Landing shows the saved-patch line. It closes Space, closes the file tree, scrolls the line into view, and scrolls horizontally to the first match on that line. It does not toggle unified and side-by-side.

### Claude's Discretion
None. The owner selected every option above.

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Product rules
- `SPEC.md` — source of truth. It does not yet define diff search. Do not invent behavior beyond the decisions in this file, and do not treat a newer head as the text under review.
- `.planning/ROADMAP.md` — v1.3 starts with search within diffs. Viewed files and revision comparison are later items, not this phase.
- `.planning/PROJECT.md` — editing stays in `$EDITOR`. Nothing is sent to GitHub from this phase.

### Current diff and search behavior
- `src/tui/search.rs` — queue `/` is an ASCII case-folded substring on the row label. Diff search uses that comparison, not that screen.
- `src/tui/panel/help.rs` — queue `/` is documented as repository or PR search. Diff keys do not yet include search. `{`/`}`, `t`/`T`, and `,`/`.` stay as they are.
- `src/tui/viewer/jump.rs` — existing cross-file jumps start after the cursor and wrap. Search uses the same start and wrap, over text matches rather than findings or threads.
- `src/tui/viewer/file.rs` — a file has `old` and `new` paths. Hunk headers are stored as rows with no line numbers. `label()` may render `old -> new` or `No text changes`; those rendered labels are not the search text.
- `src/tui/viewer/source/expand.rs` — Space loads extra context from git for the current file only. That text is outside the saved patch.
- `src/tui/model/code.rs` — an open file tree consumes keys other than `?`. `n` on the diff without a search currently tells the owner to Tab back to the draft. `/` is unbound on the draft screen.
- `src/tui/keys.rs` — `/` starts queue search only when the screen is not the draft.

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `src/tui/search.rs`: ASCII case-folded substring match. Reuse the comparison rule, not the queue result list.
- `src/tui/viewer/jump.rs`: cross-file movement that starts after the cursor and wraps in file order.
- `Viewer::select`: existing jumps already land on a row. A search hit has to land the same way and then scroll to the match.

### Established Patterns
- Queue search is a filtered list. Diff search is not. The owner chose in-place `n`/`N` and a stable counter.
- File changes clear expanded Space context in the existing jump path. A search hit closes Space even when the file does not change, so the landed line is the saved-patch line.
- Draft actions such as `n` are refused on the diff with a notice. That notice remains when no query is remembered.

### Integration Points
- Draft screen, both findings focus and code focus, plus the open file tree. A hit activates the diff and shows the line.
- Help for the diff needs a `/` line. Queue help stays unchanged.
- No store migration and no GitHub write.

</code_context>

<specifics>
## Specific Ideas

The counter reads like `17 of 40`: the number is the match's place in tree order from the top of the patch, not a count restarted at the cursor.

`No matches` is the empty-result text. An empty query is not that state.

The arrow in a rename label is not searchable. Both paths are.

</specifics>

<deferred>
## Deferred Ideas

### Later in v1.3
- Mark files as viewed.
- Compare the draft with the patch after a push. Search stays on the saved patch of the open draft.

### Not this phase
- A result list of matches.
- Searching finding text or GitHub comment bodies.
- Regular expressions.
- Unicode case-folding.
- Searching lines that appear only after Space.
- Searching the current PR head when the draft is stale.

</deferred>

---

*Phase: 13-Search within diffs*
*Context gathered: 2026-12-25*
