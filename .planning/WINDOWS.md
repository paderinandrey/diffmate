---
schema_version: 1
open_count: 0
waived_count: 1
fixed_count: 17
total_count: 18
last_updated: 2026-12-31T02:41:25.000Z
---

# Broken Windows Ledger

> Cross-phase defect register. With `workflow.windows_enforce` enabled, `/gsd-ship` blocks while `open_count > 0`.
> Waive with `gsd-tools windows waive <id> "<reason>"` (reason required).
> Mark fixed with `gsd-tools windows fixed <id>`.

| id | phase | kind | file | line | description | status | reason | recorded_at | resolved_at |
|----|-------|------|------|------|-------------|--------|--------|-------------|-------------|
| 1 | 02 | unrun-verify | .planning/milestones/v1.0-phases/02-reliability/02-03-PLAN.md |  | Cancel a running review with Ctrl-C and check the stop reason and process group. | fixed | [UAT-01](milestones/v1.0-phases/02-reliability/02-UAT.md) passed in Phase 2 acceptance. | 2026-11-01T00:15:09.889Z | 2026-12-31T02:41:25.000Z |
| 2 | 02 | unrun-verify | .planning/milestones/v1.0-phases/02-reliability/02-04-PLAN.md |  | Advance only the base branch and check draft freshness. | fixed | [UAT-02](milestones/v1.0-phases/02-reliability/02-UAT.md) passed in Phase 2 acceptance. | 2026-11-03T12:39:21.370Z | 2026-12-31T02:41:25.000Z |
| 3 | 02 | unrun-verify | .planning/milestones/v1.0-phases/02-reliability/02-06-PLAN.md |  | Check same-head reuse, forced reviews and concurrent attachment. | fixed | [UAT-03](milestones/v1.0-phases/02-reliability/02-UAT.md) passed in Phase 2 acceptance. | 2026-11-03 | 2026-12-31T02:41:25.000Z |
| 4 | 02 | unrun-verify | .planning/milestones/v1.0-phases/02-reliability/02-07-PLAN.md |  | Push during a review and check that the draft becomes stale. | fixed | [UAT-04](milestones/v1.0-phases/02-reliability/02-UAT.md) passed in Phase 2 acceptance. | 2026-11-03T13:41:54.559Z | 2026-12-31T02:41:25.000Z |
| 5 | 02 | unrun-verify | .planning/milestones/v1.0-phases/02-reliability/02-08-PLAN.md |  | Check a one-minute timeout and cleanup of the worktree and agent group. | fixed | [UAT-05](milestones/v1.0-phases/02-reliability/02-UAT.md) passed in Phase 2 acceptance. | 2026-11-03T14:03:39.652Z | 2026-12-31T02:41:25.000Z |
| 6 | 02 | deviation | src/review/signals.rs | 26 | 02-09 must fix signal cancellation after failed stop-reason persistence; the existing path warns and cancels without a durable reason, contrary to SPEC Agent contract. Timeout persistence in 02-08 retries before cancellation. | fixed |  | 2026-11-03T14:03:40.124Z | 2026-11-03T14:25:24.172Z |
| 7 | 02 | unrun-verify | .planning/milestones/v1.0-phases/02-reliability/02-09-PLAN.md |  | Stop watch with SIGTERM and check automatic requeue and restart without spending a retry. | fixed | [UAT-06](milestones/v1.0-phases/02-reliability/02-UAT.md) passed in Phase 2 acceptance. | 2026-11-03T14:30:17.120Z | 2026-12-31T02:41:25.000Z |
| 8 | 02 | unrun-verify | .planning/milestones/v1.0-phases/02-reliability/02-09-PLAN.md |  | Attach to a queued re-run without starting the automatic backlog. | fixed | [UAT-07](milestones/v1.0-phases/02-reliability/02-UAT.md) passed in Phase 2 acceptance. | 2026-11-03T14:30:17.602Z | 2026-12-31T02:41:25.000Z |
| 9 | 02 | unrun-verify | .planning/milestones/v1.0-phases/02-reliability/02-10-PLAN.md |  | Exhaust the retry budget across SIGKILL and watch restarts. | fixed | [UAT-08](milestones/v1.0-phases/02-reliability/02-UAT.md) passed in Phase 2 acceptance. | 2026-11-03T15:01:08.016Z | 2026-12-31T02:41:25.000Z |
| 10 | 02 | unrun-verify | .planning/milestones/v1.0-phases/02-reliability/02-10-PLAN.md |  | Recover after SIGKILL during preparation and agent execution without orphaned worktrees. | fixed | [UAT-09](milestones/v1.0-phases/02-reliability/02-UAT.md) passed in Phase 2 acceptance. | 2026-11-03T15:01:08.489Z | 2026-12-31T02:41:25.000Z |
| 11 | 02 | unrun-verify | src/tests/isolation/auth.rs |  | Grok live check: untrusted_worktree_canary_is_not_loaded. grok inspect on an untrusted worktree must omit its AGENTS.md and CLAUDE.md, report Project trusted: no, and show claude and cursor rules OFF via the production env. The production run must still reach the model. Passed 2026-11-14 in 31.285s. | fixed |  | 2026-11-14T16:00:00.000Z | 2026-11-14T18:27:19.000Z |
| 12 | 02 | unrun-verify | src/tests/live |  | Grok live check: live_max_turns_one_is_failed_not_no_findings is failed agent_error with subtype error_max_turns, live_clean_pr_has_no_findings is no_findings, and the bug and fork PR tests find the expected calc.py line. Passed 2026-11-14. | fixed |  | 2026-11-14T16:00:00.000Z | 2026-11-14T18:27:19.000Z |
| 13 | 04 | deviation | src/tui/tests/edit.rs |  | Editor tests live in src/tui/tests/edit.rs because decisions.rs exceeded the 100-insertion hook. | fixed | [04-02](milestones/v1.0-phases/04-review-and-publish/04-02-SUMMARY.md) Editor coverage moved to its own module and passed in 194dbe2. | 2026-11-10T15:46:56.770Z | 2026-12-31T02:41:25.000Z |
| 14 | 04 | deviation | src/tui/model.rs |  | Accepting Discard reloads queue rows after Store::discard so the latched target leaves the list. | fixed | [04-04](milestones/v1.0-phases/04-review-and-publish/04-04-SUMMARY.md) 9ae6aaf refreshes the queue after discard. The test checks the row and tracking state. | 2026-11-10T17:10:18.894Z | 2026-12-31T02:41:25.000Z |
| 15 | 04 | deviation | src/tui/tests/actions.rs |  | Task 2 has no separate test(04-04) RED commit. hk runs the full suite, so the failing tests and the implementation landed together in 9f1a62a. | waived | [04-04](milestones/v1.0-phases/04-review-and-publish/04-04-SUMMARY.md) The hook rejects failing commits. The four tests failed before the fix and passed with it in 9f1a62a. Only the separate RED commit is waived. | 2026-11-10T17:10:19.312Z | 2026-12-31T02:41:25.000Z |
| 16 | 04 | deviation | src/publish/tests/script.rs |  | Script answers pr_view, current_login, and list_my_reviews so the publish gate does not treat the trait default as a transient gh error | fixed | [04-06](milestones/v1.0-phases/04-review-and-publish/04-06-SUMMARY.md) 359493f supplied the three preflight reads. The publication tests passed. | 2026-11-10T18:38:59.087Z | 2026-12-31T02:41:25.000Z |
| 17 | 04 | deviation | src/publish/tests/crash/gh.rs | 59 | Crash remote create_review prefers a sending publication when more than one row exists | fixed | [04-09](milestones/v1.0-phases/04-review-and-publish/04-09-SUMMARY.md) 9693fd6 corrected the multi-publication fixture. The continuation test observed one POST. | 2026-11-11T08:48:39.857Z | 2026-12-31T02:41:25.000Z |
| 18 | 04 | deviation | src/publish/tests/crash/keys.rs | 160 | Continuation test calls crate::tui::serve because the runner module is private | fixed | [04-09](milestones/v1.0-phases/04-review-and-publish/04-09-SUMMARY.md) 9693fd6 used the test re-export of the same private function. The continuation test passed. | 2026-11-11T08:48:40.537Z | 2026-12-31T02:41:25.000Z |

````json
[
  {
    "id": 1,
    "kind": "unrun-verify",
    "phase": "02",
    "file": ".planning/milestones/v1.0-phases/02-reliability/02-03-PLAN.md",
    "line": null,
    "description": "Cancel a running review with Ctrl-C and check the stop reason and process group.",
    "status": "fixed",
    "reason": "[UAT-01](milestones/v1.0-phases/02-reliability/02-UAT.md) passed in Phase 2 acceptance.",
    "recorded_at": "2026-11-01T00:15:09.889Z",
    "resolved_at": "2026-12-31T02:41:25.000Z",
    "milestone": null
  },
  {
    "id": 2,
    "kind": "unrun-verify",
    "phase": "02",
    "file": ".planning/milestones/v1.0-phases/02-reliability/02-04-PLAN.md",
    "line": null,
    "description": "Advance only the base branch and check draft freshness.",
    "status": "fixed",
    "reason": "[UAT-02](milestones/v1.0-phases/02-reliability/02-UAT.md) passed in Phase 2 acceptance.",
    "recorded_at": "2026-11-03T12:39:21.370Z",
    "resolved_at": "2026-12-31T02:41:25.000Z",
    "milestone": null
  },
  {
    "id": 3,
    "kind": "unrun-verify",
    "phase": "02",
    "file": ".planning/milestones/v1.0-phases/02-reliability/02-06-PLAN.md",
    "line": null,
    "description": "Check same-head reuse, forced reviews and concurrent attachment.",
    "status": "fixed",
    "reason": "[UAT-03](milestones/v1.0-phases/02-reliability/02-UAT.md) passed in Phase 2 acceptance.",
    "recorded_at": "2026-11-03",
    "resolved_at": "2026-12-31T02:41:25.000Z",
    "milestone": null
  },
  {
    "id": 4,
    "kind": "unrun-verify",
    "phase": "02",
    "file": ".planning/milestones/v1.0-phases/02-reliability/02-07-PLAN.md",
    "line": null,
    "description": "Push during a review and check that the draft becomes stale.",
    "status": "fixed",
    "reason": "[UAT-04](milestones/v1.0-phases/02-reliability/02-UAT.md) passed in Phase 2 acceptance.",
    "recorded_at": "2026-11-03T13:41:54.559Z",
    "resolved_at": "2026-12-31T02:41:25.000Z",
    "milestone": null
  },
  {
    "id": 5,
    "kind": "unrun-verify",
    "phase": "02",
    "file": ".planning/milestones/v1.0-phases/02-reliability/02-08-PLAN.md",
    "line": null,
    "description": "Check a one-minute timeout and cleanup of the worktree and agent group.",
    "status": "fixed",
    "reason": "[UAT-05](milestones/v1.0-phases/02-reliability/02-UAT.md) passed in Phase 2 acceptance.",
    "recorded_at": "2026-11-03T14:03:39.652Z",
    "resolved_at": "2026-12-31T02:41:25.000Z",
    "milestone": null
  },
  {
    "id": 6,
    "kind": "deviation",
    "phase": "02",
    "file": "src/review/signals.rs",
    "line": 26,
    "description": "02-09 must fix signal cancellation after failed stop-reason persistence; the existing path warns and cancels without a durable reason, contrary to SPEC Agent contract. Timeout persistence in 02-08 retries before cancellation.",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-11-03T14:03:40.124Z",
    "resolved_at": "2026-11-03T14:25:24.172Z",
    "milestone": null
  },
  {
    "id": 7,
    "kind": "unrun-verify",
    "phase": "02",
    "file": ".planning/milestones/v1.0-phases/02-reliability/02-09-PLAN.md",
    "line": null,
    "description": "Stop watch with SIGTERM and check automatic requeue and restart without spending a retry.",
    "status": "fixed",
    "reason": "[UAT-06](milestones/v1.0-phases/02-reliability/02-UAT.md) passed in Phase 2 acceptance.",
    "recorded_at": "2026-11-03T14:30:17.120Z",
    "resolved_at": "2026-12-31T02:41:25.000Z",
    "milestone": null
  },
  {
    "id": 8,
    "kind": "unrun-verify",
    "phase": "02",
    "file": ".planning/milestones/v1.0-phases/02-reliability/02-09-PLAN.md",
    "line": null,
    "description": "Attach to a queued re-run without starting the automatic backlog.",
    "status": "fixed",
    "reason": "[UAT-07](milestones/v1.0-phases/02-reliability/02-UAT.md) passed in Phase 2 acceptance.",
    "recorded_at": "2026-11-03T14:30:17.602Z",
    "resolved_at": "2026-12-31T02:41:25.000Z",
    "milestone": null
  },
  {
    "id": 9,
    "kind": "unrun-verify",
    "phase": "02",
    "file": ".planning/milestones/v1.0-phases/02-reliability/02-10-PLAN.md",
    "line": null,
    "description": "Exhaust the retry budget across SIGKILL and watch restarts.",
    "status": "fixed",
    "reason": "[UAT-08](milestones/v1.0-phases/02-reliability/02-UAT.md) passed in Phase 2 acceptance.",
    "recorded_at": "2026-11-03T15:01:08.016Z",
    "resolved_at": "2026-12-31T02:41:25.000Z",
    "milestone": null
  },
  {
    "id": 10,
    "kind": "unrun-verify",
    "phase": "02",
    "file": ".planning/milestones/v1.0-phases/02-reliability/02-10-PLAN.md",
    "line": null,
    "description": "Recover after SIGKILL during preparation and agent execution without orphaned worktrees.",
    "status": "fixed",
    "reason": "[UAT-09](milestones/v1.0-phases/02-reliability/02-UAT.md) passed in Phase 2 acceptance.",
    "recorded_at": "2026-11-03T15:01:08.489Z",
    "resolved_at": "2026-12-31T02:41:25.000Z",
    "milestone": null
  },
  {
    "id": 11,
    "kind": "unrun-verify",
    "phase": "02",
    "file": "src/tests/isolation/auth.rs",
    "line": null,
    "description": "Grok live check: untrusted_worktree_canary_is_not_loaded. grok inspect on an untrusted worktree must omit its AGENTS.md and CLAUDE.md, report Project trusted: no, and show claude and cursor rules OFF via the production env. The production run must still reach the model. Passed 2026-11-14 in 31.285s.",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-11-14T16:00:00.000Z",
    "resolved_at": "2026-11-14T18:27:19.000Z",
    "milestone": null
  },
  {
    "id": 12,
    "kind": "unrun-verify",
    "phase": "02",
    "file": "src/tests/live",
    "line": null,
    "description": "Grok live check: live_max_turns_one_is_failed_not_no_findings is failed agent_error with subtype error_max_turns, live_clean_pr_has_no_findings is no_findings, and the bug and fork PR tests find the expected calc.py line. Passed 2026-11-14.",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-11-14T16:00:00.000Z",
    "resolved_at": "2026-11-14T18:27:19.000Z",
    "milestone": null
  },
  {
    "id": 13,
    "kind": "deviation",
    "phase": "04",
    "file": "src/tui/tests/edit.rs",
    "line": null,
    "description": "Editor tests live in src/tui/tests/edit.rs because decisions.rs exceeded the 100-insertion hook.",
    "status": "fixed",
    "reason": "[04-02](milestones/v1.0-phases/04-review-and-publish/04-02-SUMMARY.md) Editor coverage moved to its own module and passed in 194dbe2.",
    "recorded_at": "2026-11-10T15:46:56.770Z",
    "resolved_at": "2026-12-31T02:41:25.000Z",
    "milestone": null
  },
  {
    "id": 14,
    "kind": "deviation",
    "phase": "04",
    "file": "src/tui/model.rs",
    "line": null,
    "description": "Accepting Discard reloads queue rows after Store::discard so the latched target leaves the list.",
    "status": "fixed",
    "reason": "[04-04](milestones/v1.0-phases/04-review-and-publish/04-04-SUMMARY.md) 9ae6aaf refreshes the queue after discard. The test checks the row and tracking state.",
    "recorded_at": "2026-11-10T17:10:18.894Z",
    "resolved_at": "2026-12-31T02:41:25.000Z",
    "milestone": null
  },
  {
    "id": 15,
    "kind": "deviation",
    "phase": "04",
    "file": "src/tui/tests/actions.rs",
    "line": null,
    "description": "Task 2 has no separate test(04-04) RED commit. hk runs the full suite, so the failing tests and the implementation landed together in 9f1a62a.",
    "status": "waived",
    "reason": "[04-04](milestones/v1.0-phases/04-review-and-publish/04-04-SUMMARY.md) The hook rejects failing commits. The four tests failed before the fix and passed with it in 9f1a62a. Only the separate RED commit is waived.",
    "recorded_at": "2026-11-10T17:10:19.312Z",
    "resolved_at": "2026-12-31T02:41:25.000Z",
    "milestone": null
  },
  {
    "id": 16,
    "kind": "deviation",
    "phase": "04",
    "file": "src/publish/tests/script.rs",
    "line": null,
    "description": "Script answers pr_view, current_login, and list_my_reviews so the publish gate does not treat the trait default as a transient gh error",
    "status": "fixed",
    "reason": "[04-06](milestones/v1.0-phases/04-review-and-publish/04-06-SUMMARY.md) 359493f supplied the three preflight reads. The publication tests passed.",
    "recorded_at": "2026-11-10T18:38:59.087Z",
    "resolved_at": "2026-12-31T02:41:25.000Z",
    "milestone": null
  },
  {
    "id": 17,
    "kind": "deviation",
    "phase": "04",
    "file": "src/publish/tests/crash/gh.rs",
    "line": 59,
    "description": "Crash remote create_review prefers a sending publication when more than one row exists",
    "status": "fixed",
    "reason": "[04-09](milestones/v1.0-phases/04-review-and-publish/04-09-SUMMARY.md) 9693fd6 corrected the multi-publication fixture. The continuation test observed one POST.",
    "recorded_at": "2026-11-11T08:48:39.857Z",
    "resolved_at": "2026-12-31T02:41:25.000Z",
    "milestone": null
  },
  {
    "id": 18,
    "kind": "deviation",
    "phase": "04",
    "file": "src/publish/tests/crash/keys.rs",
    "line": 160,
    "description": "Continuation test calls crate::tui::serve because the runner module is private",
    "status": "fixed",
    "reason": "[04-09](milestones/v1.0-phases/04-review-and-publish/04-09-SUMMARY.md) 9693fd6 used the test re-export of the same private function. The continuation test passed.",
    "recorded_at": "2026-11-11T08:48:40.537Z",
    "resolved_at": "2026-12-31T02:41:25.000Z",
    "milestone": null
  }
]
````
