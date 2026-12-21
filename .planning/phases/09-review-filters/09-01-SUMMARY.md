---
phase: 09-review-filters
plan: 01
milestone: v1.2
completed: 2026-12-21
---

# Review filters

[Phase 9](09-01-PLAN.md) adds per-draft filtering to the [interactive review](../../../docs/install.md#review-filters).

- F opens a pending selection. Enter applies it, Esc cancels and 0 clears it. The active selection shows matching and total counts.
- AI severity applies to findings in the draft, diff, file tree and jumps. Older drafts can use severity without a saved patch.
- GitHub status and opening author apply together. Replies remain attached. The tree and discussion jumps include resolved threads when they match a GitHub filter.
- Refresh keeps the selected filters even if an author disappears. Switching drafts clears them.
- The original IDs, decisions, progress, preview and publication checks use the complete draft. Bulk acceptance is unavailable when it would accept hidden undecided findings.

## Verification

Both nextest runs passed 686 tests with nine live tests skipped. Line coverage reached 91.74%. Build, lint, documentation links, dependency age and cargo-deny checks passed. Cargo-deny retained the existing warnings for duplicate fancy-regex and syn versions and yanked pin-project-lite 0.2.17.

An isolated release binary showed one of four AI findings and one of three threads after filtering. The matching thread included another author's reply. The tree reported the same counts. Jumping to a resolved, outdated discussion kept it separate from the code. All four findings stayed undecided and no publication was created.

The remaining v1.2 work concerns explicit GitHub actions. Confirm the write workflow before implementing replies, resolution and reopening.
