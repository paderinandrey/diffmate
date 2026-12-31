# Roadmap: diffmate

## Activity Log

Press `L` from the queue, a draft or the diff to see poll health and the last 500 review events. [Using the log](../docs/install.md#activity-log) · [Local verification](phases/12.1-activity-log/12.1-01-SUMMARY.md)

## Milestones

[PR #31](https://github.com/paderinandrey/diffmate/pull/31) delivered the v1.3 and v1.4 features together. Both passed [acceptance on two revisions](phases/13-search-within-diffs/13-UAT.md) on 2026-12-31. These are feature milestones, not release tags.

### v1.4 Repeat reviews

`C` [compares findings](../docs/install.md#reviewing-another-push) with the previous successful review. **New** and **Remaining** findings need fresh decisions. A missing finding stays **Uncertain** unless the reviewer supplies evidence of a fix on a different head (**Fixed**).

### Earlier milestones

- **v1.3 Large reviews** — [Phase 13](#phase-13-search-within-diffs) covered `/` search across the saved patch and `n`/`N` navigation. The same PR added local `V` marks and code comparison. Only unchanged file patches carry marks forward. The code tab compares reviewed commits, never an unreviewed push.
- **v1.2 Files and discussions** — [File tree and navigation](phases/07-review-navigation/07-01-SUMMARY.md), discussion refresh, filters and thread actions.
- **v1.1 Interactive Review** — [Phase 6](phases/06-interactive-review/06-01-PLAN.md) · [Local verification](phases/06-interactive-review/06-01-SUMMARY.md)

- ✅ **v1.0 SPEC** — Phases 1-5 (shipped 2026-11-14)

## Phases

- [x] **Phase 13: Search within diffs** — [Verified](phases/13-search-within-diffs/13-VERIFICATION.md) across the saved patch of the open draft (completed 2026-12-31).

- [x] Phase 12.3 — [GitHub read retries](phases/12.3-github-read-retries/12.3-01-SUMMARY.md) before automatic reviews, with persisted retry limits and Activity Log updates.

- [x] Phase 12.2 — [Own and merged PRs](phases/12.2-own-and-merged-reviews/12.2-01-SUMMARY.md), opt-in discovery by author and manual review of the original diff after a merge.

- [x] Phase 12.1 — [Activity Log](phases/12.1-activity-log/12.1-01-SUMMARY.md), with local SQLite history and a read-only TUI view.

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

### Phase 13: Search within diffs

**Goal:** Search the saved patch of the open draft across every changed file and jump to each match.
**Requirements**: [D-01 through D-16](phases/13-search-within-diffs/13-CONTEXT.md)
**Depends on:** Phase 12.3
**Plans:** 1/1 plans complete
**Verification:** [16/16 decisions](phases/13-search-within-diffs/13-VERIFICATION.md) · [7/7 acceptance checks](phases/13-search-within-diffs/13-UAT.md)

Plans:
- [x] [13-01](phases/13-search-within-diffs/13-01-SUMMARY.md) — Search the saved patch of the open draft and jump to each match.
