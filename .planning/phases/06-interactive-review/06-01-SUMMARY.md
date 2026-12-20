---
phase: 06-interactive-review
plan: 01
milestone: v1.1
completed: 2026-12-20
---

# Interactive review

Implemented [06-01](06-01-PLAN.md) locally on `feat/interactive-diff`.
The [operator guide](../../../docs/install.md#interactive-review) covers the new controls.

## Changes

- SQLite v7 keeps the exact bounded agent patch and the available GitHub review threads with the draft. Older drafts still open in list mode.
- The Ratatui viewer shares the anchor parser with the agent review. Syntect provides bundled syntax definitions and themes without an external highlighter.
- Inline AI decisions use the existing keep, drop and edit actions. The viewer shows GitHub replies and resolution at review time. Outdated or unverifiable positions stay separate.
- Unified and paired views use the same entries. Context expansion and editor access read the recorded commits in the local clone. Editor copies are private, read-only and temporary.

## Verification

- Both nextest runs passed 646 tests each. The coverage run reached 91.26% line coverage. The nine ignored live checks were excluded.
- The build, lint, Markdown links, dependency versions and cargo-deny gates passed. Cargo-deny warned about duplicate versions of fancy-regex and syn and the yanked transitive pin-project-lite 0.2.17.
- A release binary in a terminal with an isolated home and a synthetic PR rendered both layouts, folded comments, hid and restored GitHub threads, and previewed one kept inline finding. SQLite recorded the right-side keep and left-side drop, zero publications and no new jobs.
- A local Git fixture with a newer tip verified pinned context, source line selection, private file permissions and editor cleanup. The migration suite verified v6 backup and upgrade.

## Remaining scope

Owner acceptance and release are pending. No authenticated live review, GitHub publication, thread reply or resolution was performed.
