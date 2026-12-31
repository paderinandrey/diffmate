---
gsd_state_version: "1.0"
milestone: v1.4
milestone_name: Repeat reviews
current_phase: 13
current_phase_name: Search within diffs
status: completed
stopped_at: Phase 13 complete — no further phase scheduled
last_updated: "2026-12-31T02:26:46.416Z"
last_activity: 2026-12-31
last_activity_desc: Phase 13 verified; v1.3 and v1.4 features accepted
state_head: a57fa903cfb76efe137b33e7b28613120ec57353
progress:
  total_phases: 1
  completed_phases: 1
  total_plans: 1
  completed_plans: 1
  percent: 100
---

# Project State

## Project Reference

See: [PROJECT.md](PROJECT.md) (updated 2026-12-31)

**Core value:** Every PR where my review is directly requested gets an honest, ready-to-read draft without manual steps, and nothing reaches GitHub under my name until I act.
**Current focus:** Phase 13 is complete. The next milestone has not been selected.
**Source of truth:** SPEC.md wins over every file under .planning/

## Current Position

Phase: 13 (Search within diffs) — complete
Plan: [13-01](phases/13-search-within-diffs/13-01-PLAN.md)
Progress: 100% (1/1 plans complete)
Status: [Verified](phases/13-search-within-diffs/13-VERIFICATION.md) · [Acceptance passed](phases/13-search-within-diffs/13-UAT.md)
Last activity: 2026-12-31 — Phase 13 verified; v1.3 and v1.4 features accepted

[Large reviews and repeat reviews](ROADMAP.md#milestones) landed together in [PR #31](https://github.com/paderinandrey/diffmate/pull/31). Phase 13 was the search plan for v1.3. Viewed files, code comparison and the v1.4 finding groups were accepted alongside it, without additional numbered plans.

## Performance Metrics

**Velocity:**
- Total plans completed: 54

**By Phase:**

| Phase | Plans | Total | Avg/Plan |
|-------|-------|-------|----------|
| 01 | 12 | - | - |
| 04 | 10 | - | - |
| 05 | 3 | - | - |
| 03 | 8 | - | - |
| 2 | 10 | - | - |
| 06 | 1 | - | - |
| 07 | 1 | - | - |
| 08 | 1 | - | - |
| 09 | 1 | - | - |
| 10 | 1 | - | - |
| 11 | 1 | - | - |
| 12 | 1 | - | - |
| 12.1 | 1 | - | - |
| 12.2 | 1 | - | - |
| 12.3 | 1 | - | - |
| 13 | 1 | 90 min | 90 min |

**Recent Trend:**
- Last 5 plans: -
- Trend: -

*Updated after each plan completion*
**Per-Plan Metrics:**

| Plan | Duration | Tasks | Files |
|------|----------|-------|-------|
| Phase 01 P03 | 9 min | 2 tasks | 12 files |
| Phase 01 P01 | 115 min | 3 tasks | 10 files |
| Phase 01 P04 | 23 min | 1 tasks | 41 files |
| Phase 01 P05 | 14 min | 3 tasks | 23 files |
| Phase 01 P06 | 12 min | 2 tasks | 18 files |
| Phase 01 P07 | 14 min | 3 tasks | 25 files |
| Phase 01 P08 | 18 min | 3 tasks | 19 files |
| Phase 01 P09 | 17 min | 3 tasks | 38 files |
| Phase 01 P10 | 25 min | 2 tasks | 29 files |
| Phase 01 P11 | 25min | 2 tasks | 25 files |
| Phase 01 P02 | 15 min | 2 tasks | 1 files |
| Phase 01 P12 | 70 min | 2 tasks | 10 files |
| Phase 04 P01 | 44min | 2 tasks | 35 files |
| Phase 04 P02 | 57min | 2 tasks | 13 files |
| Phase 04 P03 | 36min | 3 tasks | 24 files |
| Phase 04 P04 | 30min | 2 tasks | 9 files |
| Phase 04 P05 | 38min | 3 tasks | 18 files |
| Phase 04 P06 | 41 min | 2 tasks | 28 files |
| Phase 04 P07 | 43 min | 3 tasks | 29 files |
| Phase 04 P08 | 53min | 3 tasks | 33 files |
| Phase 04 P10 | 15 min | 2 tasks | 3 files |
| Phase 04 P09 | 22 min | 2 tasks | 3 files |

## Accumulated Context

### Decisions

Decisions are logged in PROJECT.md Key Decisions table.
Recent decisions affecting current work:

- [Init]: DEC-stack locked: Rust, Ratatui, tokio, rusqlite (bundled SQLite), jsonschema, gh CLI
- [Init]: Exactly five phases, one per SPEC delivery slice, SPEC order; success criteria are the slice's "Done when" items
- [Init]: Latest stable versions of all libraries and tooling, looked up at the time of use; no pinned versions in planning docs
- [Init]: GSD lightweight mode; PRs via `gh pr create --assignee @me` then `@codex review`; no agent attribution; no code comments by default
- [Phase 01]: 01-03: test support split into envelope.rs and fake_call.rs behind re-exports in fake_claude.rs to stay within the 100-line commit hook
- [Phase 01]: 01-01: schema_form full, no CLI schema file; agent auth env is PATH, HOME, USER, LOGNAME
- [Phase 01]: 01-01 (A1): agent PATH gets a git wrapper forcing GIT_CONFIG_GLOBAL=/dev/null and GIT_CONFIG_NOSYSTEM=1; DeferredToolPlaceholder accepted as inert, tool set is Glob, Grep, Read, StructuredOutput, DeferredToolPlaceholder
- [Phase 01]: ClaudeCli installs the PATH git wrapper (owner decision A1) in RUN/prompt/bin; 01-05 does not own it
- [Phase 01]: Envelope check 4 (status vs findings) is in classify from the tracer; previous_finding_id stored NULL with a run warning until 01-07
- [Phase 01]: ReviewResult carries expect(dead_code) for run_id; remove it when first read
- [Phase 01]: 01-05: a non-zero exit with an otherwise clean success envelope is classified agent_error; only exit 0 may produce succeeded
- [Phase 01]: 01-05: probe functions return Box<FailureDetail> (clippy result_large_err); the probe passes only on the recorded input-error text with a non-zero exit, everything else is inconclusive and fails closed
- [Phase 01]: 01-06: core.symlinks false in the clone config so PR symlinks reach the agent as plain files; branch names are rejected, not escaped, before any refspec is built
- [Phase 01]: 01-07: anchors keyed by new path (old path for deleted files); LEFT lines of renamed files recorded under the new path
- [Phase 01]: 01-07: D-04 output prints a blank line after the header only when something follows; unanchored blocks have no trailing blank line; LEFT anchors print like RIGHT ones
- [Phase 01]: 01-07: sanitize also strips U+061C as a bidirectional control
- [Phase 01]: 01-08: recovery marks every running run interrupted: crash and fails every running review job; Phase 1 stores no stop cause, so shutdown and user_cancel causes arrive with 01-10 and Phase 2
- [Phase 01]: 01-08: Store::open_read_only returns None for a missing file or user_version 0; status never opens read-write
- [Phase 01]: 01-09: TreeEntry carries the ls-tree size so a truncated rules file states its real total; context run warnings cover truncation only, gh failures are stated inside the files
- [Phase 01]: 01-09: graphql owner and name go through -f (raw) and only the number through -F; a rules symlink is followed one hop only to a plain single-component regular file
- [Phase 01]: 01-10: cancellation races whole resolve and prepare steps via a watch channel; a cancelled run is failed (interrupted) with a NULL cause
- [Phase 01]: 01-10: rustix 1.1.5 (std, process) added for group signals without unsafe; tokio stays 1.53.3 because 1.54.0 is under 3 days old
- [Phase 01]: 01-11: isolation controls for rules/CLAUDE.md and agents/commands/skills use a CLAUDE.md at the add-dir root (with CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD=1) and an open control without --tools and --disable-slash-commands; the settings env redirect target is a recording endpoint, not a connection counter
- [Phase 01]: Plan 01-02: the owner asked the orchestrator to create the private fixture repository paderinandrey/diffmate-fixtures, the fork tileforge/diffmate-fixtures and three PRs, superseding for this plan only the CONTEXT.md rule that Claude does not create repositories or PRs
- [Phase 01]: 01-12: live tests run once each; the e2e gate run excluded them to avoid a second model call
- [Phase 01]: 01-12: mise.toml keeps hk as a plain version string because scripts/deps.sh parses that form
- [Phase 01]: UAT: substitute isolation controls kept (owner decision 2026-10-22, option a); D6 residual risk accepted; `MIT-0` allowed in deny.toml
- [Phase 03]: A different head on the one queued automatic job resets retry_count to 0 and next_attempt_at to now plus debounce. The same head does not move that timer. A head change during a run is stored by the existing post-agent set_known_head, then scheduled. Phase 02 UAT stays open.

Phase 02 checkpoint answers (2026-11-01): the owner selected `additive-backup`
for 02-01 and replied `approved` for the `toml` dependency in 02-02.
Both Task 1 blocking-human gates are satisfied; do not ask again.
- [Phase 04]: ratatui 0.30.2 with default features off and only the crossterm feature; crossterm is not a direct dependency
- [Phase 04]: EDITOR is an argv split on ASCII whitespace and spawned with tokio::process, with no shell and no fallback.
- [Phase 04]: The editor temp file is mode 0700 under the cache directory and is deleted after the read. Scripted tests do not suspend the terminal.
- [Phase 04]: One confirm writes the snapshot, the pending publication, and the queued publish job in one Immediate transaction.
- [Phase 04]: execute_publish commits sending before create_review and builds the review from that snapshot.
- [Phase 04]: A second confirm returns Blocked while a publication is pending, sending, or unknown. A submitted draft returns DraftSubmitted. A unique jobs.publication_id conflict returns Blocked and rolls back.
- [Phase 04]: Keep is the highlighted confirm choice. Enter on Keep closes the modal and does not call Store::discard.
- [Phase 04]: Enter on Discard calls Store::discard and reloads queue rows so the target leaves the list.
- [Phase 04]: Opening a PR spawns the platform open program with one argument, PrRef::web_url. A spawn error is drawn.
- [Phase 04]: n calls Store::enqueue_review with JobOrigin::Manual and force false. The explanation is shown when the lock holder is not Role::Watch.
- [Phase 04]: a sends APPROVE, r sends REQUEST_CHANGES, and c sends COMMENT. A head that differs from the run head returns without a stale question. Stale confirmation stays in 04-06.
- [Phase 04]: tui serves publish jobs only. The next reconcile or sync job ends the loop. A queued review job stays queued. The queue shows runner: tui while this process holds the lock.
- [Phase 04]: A second publish key while a publication is pending is Blocked. A submitted draft draws this draft is already submitted and posts nothing further.
- [Phase 04]: u asks first. Keep queued is highlighted. The other choice abandons the publication with reason cancelled by me and cancels the queued job. A started publication stays as it is. q leaves it pending.
- [Phase 04]: 04-06: Don't send is highlighted for a stale draft and for a head that moved. Send anyway stores the fetched head as confirmed_sha. commit_id stays the run head.
- [Phase 04]: 04-06: Decline sets the job cancelled and the publication abandoned with reason declined in one transaction. Redelivery fails that job and does not insert a publication.
- [Phase 04]: 04-06: A pending review matches the exact login and the exact state PENDING. 408, 429, and 500-599 retry. Any other 4xx, including 401 and 403, abandons immediately. create_review is not retried.
- [Phase 04]: In-process crash points are an AtomicU8 and Hold. set_var is unsafe in edition 2024. DIFFMATE_CRASH_POINT still hangs a child process.
- [Phase 04]: A running publish that is still pending is requeued. sending and unknown fail with outcome unknown. submitted succeeds the job. rejected and abandoned fail without another POST.
- [Phase 04]: Recovery inserts one reconcile job per unknown publication and does not call gh. A second recovery does not duplicate a queued or running reconcile.
- [Phase 04]: create_review is bounded at 30 seconds. A timeout, a network error, or HTTP 500-599 leaves unknown. Other HTTP statuses, including 401, 403, and 422, reject. The POST is not retried.
- [Phase 04]: Reconcile submits only from unknown when a review by the current login contains the publication marker. A missing marker or a failed list leaves unknown.
- [Phase 04]: y enqueues one reconcile and runs it. b highlights Leave unknown. Abandon writes confirmed by me.
- [Phase 04]: Watch runs one due publish, reconcile, or sync job on the one-second lock poll while the agent future stays pending. Shutdown uses request_stop.
- [Phase 04]: Comment sync is queued in the submitted transaction, retries the same job 60 seconds later via next_attempt_at, and never calls create_review.
- [Phase 04]: previous.json reads isResolved for linked inline findings. A failed read writes unknown and does not fail the review. Body findings stay none.
- [Phase 04]: Status and the queue join the latest review job, so a later publish or sync does not replace the review run. — Retry text uses that same review job. Publication state, draft freshness, and both ORDER BY clauses stay as they were.
- [Phase 04]: tui serve runs a due sync with execute_sync and continues the loop; later() owns next_attempt_at
- [Phase 04]: A second POST is another create_review of the same publication. The continuation fixture uses another draft only so its job id sorts after the sync.
- [Phase 04]: The crash remote create_review check prefers a sending publication when more than one row exists.
- [Phase 05]: doctor prints five lines and does not take the runner lock or migrate. user_version stays 5. A broken config.toml fails only the storage line.
- [Phase 05]: Install instructions are docs/install.md. The plist stays in dotfiles. Umask is the string 0077.
- [Phase 05]: The owner marked the reboot check pass. Phase 2 stays unaccepted.
- [Phase 03]: The owner marked both live queue checks pass on 2026-11-12. Phase 2 stays open.
- [Phase 02]: On 2026-11-14 the owner replaced LIVE-01 and LIVE-02 with Grok checks: an untrusted-worktree canary that still authenticates, a turn limit as failed, a clean PR as no_findings, and bug and fork PRs finding the expected line. Phase 2 stays unaccepted until those checks run.
- [Phase 02]: On 2026-11-14 the owner accepted phase 2 after the five Grok checks passed (nextest c3965e45, exit 0). The ignored Claude isolation checks stay the slice 1 record.

### Roadmap Evolution

- Phase 13 completed: [search decisions](phases/13-search-within-diffs/13-CONTEXT.md) D-01 through D-16 verified. Search reads the open draft's saved patch, not a newer head or expanded context.

### Pending Todos

None yet.

### Blockers/Concerns

- [Phase 1]: Tool-level confinement (an agent Read outside the worktree or through a symlink) has no direct control; accepted in Phase 1 UAT (01-11 coverage D6)
- [Phase 1]: Isolation is proven per Claude CLI version (last: 2.1.311); rerun `mise run test:e2e` after a CLI upgrade
- [Phase 3]: macOS notifications use `osascript` with no new crate (D-01). A give-up names the failure reason.

### Quick Tasks Completed

| # | Description | Date | Commit | Directory |
|---|-------------|------|--------|-----------|
| 261020-5pn | Set up dev environment and tooling | 2026-10-20 | 5c54d34 | [261020-5pn-set-up-dev-environment-and-tooling](./quick/261020-5pn-set-up-dev-environment-and-tooling/) |

## Deferred Items

Items acknowledged and deferred at milestone close, most recent first:

| Category | Item | Status | Deferred At | Milestone |
|----------|------|--------|-------------|-----------|
| *(none)* | | | | |

## Session Continuity

Last session: 2026-12-31T02:26:46.416Z
Stopped at: Phase 13 complete — no further phase scheduled
Resume file: None

## Operator Next Steps

- The owner decides whether to add the accepted behavior to [SPEC.md](../SPEC.md). Until then, use the [Phase 13 decisions](phases/13-search-within-diffs/13-CONTEXT.md) for search and the [repeat review guide](../docs/install.md#reviewing-another-push) for the tested comparison behavior.
- Review the older entries in [WINDOWS.md](WINDOWS.md) separately. No Phase 13 acceptance checks remain open.
