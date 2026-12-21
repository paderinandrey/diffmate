---
phase: 08-discussion-refresh
plan: 01
milestone: v1.2
completed: 2026-12-21
---

# Discussion refresh

[Phase 8](08-01-PLAN.md) adds manual refresh from the draft, diff and file tree. The [operator guide](../../../docs/install.md#interactive-review) describes the keyboard controls and snapshot lifetime.

- Uppercase G reads GitHub discussions with the existing five-second timeout. Esc cancels a pending read. Neither action changes review decisions or enqueues work.
- The viewer keeps the fresh discussions in memory until the draft closes or changes. It identifies threads by GitHub ID, falling back to a unique matching first comment for legacy snapshots.
- The last known PR head is updated only if a newer observation has not superseded the request. Threads from a different revision appear separately. The reviewed patch and saved snapshot stay intact.
- The saved and refreshed views share the existing size and page limits. The viewer labels partial snapshots and keeps the current view on API errors.

## Verification

Both nextest runs passed 677 tests. Line coverage reached 91.65%. Nine ignored live tests were excluded. Build, lint, dependency age, documentation links and cargo-deny checks passed. The duplicate dependency and yanked transitive dependency warnings are unchanged.

In a release binary with a temporary home and a local GitHub CLI fixture, a new reply and a resolved discussion reduced the open count from two to one. After a failed refresh the last response remained visible. SQLite still contained one run, one job, four undecided findings and zero publications. The original discussion was still open in storage.

Next in v1.2 are filters for author, discussion status and finding severity.
