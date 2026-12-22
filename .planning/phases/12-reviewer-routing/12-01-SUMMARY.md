---
phase: 12-reviewer-routing
plan: 01
completed: 2026-12-22
---

# Codex and reviewer selection

The [owner-approved policy](../../../SPEC.md#reviewer-selection) keeps Grok as the default. The [configuration guide](../../../docs/install.md#choosing-a-reviewer) covers explicit selection, auto mode and the Codex allowlist. Git commit trailers influence selection only among permitted reviewers. A manual selection travels with its job. A retry of that revision keeps the original reviewer and model and rechecks access.

Schema v9 records reviewer information on runs and keeps manual overrides on jobs. Historical drafts retain their original data. The CLI, status and draft show the additional routing information when relevant. Grok keeps its native and Cursor modes. Publication remains an owner decision.

## Verification

- Both nextest runs passed all 743 tests with 91.48% line coverage. Fixtures cover manual handoff to watch, automatic selection from real Git trailers, repository restrictions, pinned retries, cache separation, protocol validation, schema migration and draft preservation.
- The release build and lint, documentation links, dependency age and cargo-deny checks passed.
- A local loopback server exercised Codex CLI 0.179.0 with synthetic input and the wire schema. The captured request omitted the instruction canaries and exposed no command, file, web, MCP or subagent tools. The remaining message tool was not invoked. Doctor checked the installed CLI in an isolated environment.
- After [PR #22](https://github.com/paderinandrey/diffmate/pull/22) merged, one live review of a fixture PR found the expected issue on the correct line. The installed watcher now uses automatic selection with an explicit repository allowlist.

The next product item is the [Activity Log](../../ROADMAP.md#activity-log), followed by large reviews in v1.3.
