# Roadmap: diffmate

## Activity Log

Before v1.3, add a read-only TUI screen that follows `watch` events without requiring a second terminal.

- Show the last successful GitHub poll and any later polling error so an empty queue is distinguishable from a failed check.
- Follow each direct review request from detection through the queue to the start of the review. Show timestamps, repository, PR number, reviewer and selection reason when available.
- Show the finding count when a draft is ready. On failure, show the reason and the next retry time if one is scheduled.
- Refresh automatically. Opening the log must never start a review or publish to GitHub.

Decide how to open the screen, where events come from and how long to keep them before implementation.

## Milestones

- **v1.2 Files and discussions** — [Phase 7](phases/07-review-navigation/07-01-PLAN.md) starts with the changed-file tree and comment navigation.
- **v1.3 Large reviews** — search within diffs, mark files as viewed and compare revisions after a push.
- **v1.4 Repeat reviews** — distinguish fixed, remaining, new and uncertain findings across runs.

- **v1.1 Interactive Review** — [Phase 6](phases/06-interactive-review/06-01-PLAN.md) · [Local verification](phases/06-interactive-review/06-01-SUMMARY.md)

- ✅ **v1.0 SPEC** — Phases 1-5 (shipped 2026-11-14)

## Phases

- [x] Phase 11 — [Grok output compatibility](phases/11-grok-compatibility/11-01-SUMMARY.md), verified against a synthetic example after the [v1.2 merge](https://github.com/paderinandrey/diffmate/pull/20).
- [x] Phase 12 — [Codex and reviewer selection](phases/12-reviewer-routing/12-01-SUMMARY.md), verified with local fixtures. Codex requires explicit repository permission and a model.

- [x] Phase 7 — [File tree and comment navigation](phases/07-review-navigation/07-01-SUMMARY.md), verified locally.
- [x] Phase 8 — [Refresh GitHub discussions](phases/08-discussion-refresh/08-01-SUMMARY.md) without a new agent run, verified locally.
- [x] Phase 9 — [Review filters](phases/09-review-filters/09-01-SUMMARY.md) for author, status and severity, verified locally.
- [x] Phase 10 — [Reply, resolve and reopen](phases/10-thread-actions/10-01-SUMMARY.md) on a selected GitHub thread, verified with a local fixture.
- [x] Phase 6 — Interactive review merged in [PR #19](https://github.com/paderinandrey/diffmate/pull/19). Release and live acceptance remain separate.

<details>
<summary>✅ v1.0 SPEC (Phases 1-5) — SHIPPED 2026-11-14</summary>

- [x] Phase 1: Single review (12/12 plans) — completed 2026-10-27
- [x] Phase 2: Reliability (10/10 plans) — completed 2026-11-14
- [x] Phase 3: Queue (8/8 plans) — completed 2026-11-12
- [x] Phase 4: Review and publish (10/10 plans) — completed 2026-11-11
- [x] Phase 5: Daily use (3/3 plans) — completed 2026-11-11

Full phase details: [v1.0-ROADMAP.md](milestones/v1.0-ROADMAP.md).

</details>
