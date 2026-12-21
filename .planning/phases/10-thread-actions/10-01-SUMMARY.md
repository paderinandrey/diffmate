---
phase: 10-thread-actions
plan: 01
milestone: v1.2
completed: 2026-12-21
---

# GitHub thread actions

[Phase 10](10-01-PLAN.md) implements the owner's choice of editor composition, preview and a separate confirmation with Cancel selected for each action. The [operator guide](../../../docs/install.md#reply-resolve-and-reopen) covers keyboard controls and recovery.

- R composes a reply in the configured editor. X offers the explicit transition from the selected discussion's current state. Both require a stable thread ID and matching revision.
- SQLite v8 stores confirmed actions. Watch and standalone TUI use the existing runner lock. Before the single write, the runner checks the account, pending reviews, head, thread contents and permission. An interrupted check fails without sending. An interrupted write has an unknown outcome and cannot be replayed by recovery.
- After success the TUI refreshes the open discussion. The published review workflow and local finding decisions remain separate.

## Verification

Both nextest runs passed 699 tests, with nine live checks excluded. Line coverage reached 91.54%. The release build, lint, Markdown links, dependency freshness and cargo-deny checks passed with the existing duplicate dependency and yanked transitive dependency warnings.

In an isolated terminal the release binary upgraded a synthetic v7 database and created the backup. Accepting the default cancellation left the queue empty. A local GitHub CLI fixture recorded exactly one reply, one resolution and one reopening. The discussion count updated after each transition. All four findings stayed undecided and zero review publications were created.

No live GitHub mutation was sent. The remaining acceptance work is to verify the real workflow on an explicitly authorized fixture PR before release.
