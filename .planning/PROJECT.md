# diffmate

## What This Is

diffmate is a personal pull-request review agent written in Rust. For every PR where my review is directly requested, an agent reviews the change in an isolated git worktree and diffmate prepares a draft: findings anchored to diff lines, an optional limitation, and up to two future improvements. I read the draft, decide on every finding, edit what I keep, and submit the review myself. It runs on my own macOS machine with my own `gh` credentials. Public repo: paderinandrey/diffmate.

In this project "I", "my", and "me" mean the single user and owner, the same voice SPEC.md uses.

## Core Value

Every PR where my review is directly requested gets an honest, ready-to-read draft without manual steps, and nothing reaches GitHub under my name until I act.

## Source of Truth

**`SPEC.md` (repo root) is the source of truth. If SPEC.md and anything in `.planning/` differ, SPEC.md wins.** That covers this file, REQUIREMENTS.md, ROADMAP.md, STATE.md, and the digests under `.planning/intel/`.

- `SPEC.md`: the design, states, required properties, delivery slices, and stack (ingest precedence 0).
- `prompts/review.md`: the review rules, passed to Grok and adapted for the Codex context (ingest precedence 1). Its finding-writing rules are agent behavior, not project requirements.
- `schemas/review.schema.json`: the review output schema that SPEC.md designates (JSON Schema draft 2020-12).
- `.planning/intel/`: a derived digest of the above. Use it as an index, never as an override.
- The job x publication transitions table lives only in SPEC.md ("Transitions"). Planning artifacts reference it and never copy it.

## Success Metric

- The five SPEC delivery slices each pass their "Done when" scenarios by hand.
- Day to day: every PR where my review is directly requested gets a ready draft without manual steps, and nothing reaches GitHub without my action.

## Requirements

### Validated

- ✓ Single review (REV-01 to REV-12): `diffmate review <url>` and `diffmate status`, isolated review, output validation, runner lock, bare clone and worktree — Phase 1, v1.0
- ✓ Review and publish (PUB-01 to PUB-15): `diffmate tui`, decisions, editing, one publication, reconciliation, and comment sync — Phase 4, v1.0
- ✓ Daily use (OPS-01 to OPS-05): launchd install instructions and `diffmate doctor` — Phase 5, v1.0
- ✓ Queue (QUE-01 to QUE-11): `diffmate watch`, tracking, debounce, retries, macOS notifications, and job handoff — Phase 3, v1.0
- ✓ Reliability (REL-01 to REL-13): idempotent runs, crash recovery, draft freshness, timeouts, `--force`, signal handling, job attachment — Phase 2, v1.0
- Search the open draft's saved patch across all changed files — [Phase 13 verification](phases/13-search-within-diffs/13-VERIFICATION.md), v1.3.
- Carry viewed marks across unchanged patches and compare code and findings after a push — [repeat-review acceptance](phases/13-search-within-diffs/13-UAT.md), v1.3 and v1.4.

### Active

[GitHub read retries](phases/12.3-github-read-retries/12.3-01-SUMMARY.md) keep automatic reviews queued during temporary lookup failures.

## Current State

Phase 6 passed [local verification](phases/06-interactive-review/06-01-SUMMARY.md) on 2026-12-20. [PR #19](https://github.com/paderinandrey/diffmate/pull/19) merged on 2026-12-21. [PR #20](https://github.com/paderinandrey/diffmate/pull/20) merged on 2026-12-21 and the v1.2 build was installed.

v1.0 SPEC shipped on 2026-11-14. Five phases, 43 plans. The review agent is the grok CLI. Archive: `.planning/milestones/v1.0-ROADMAP.md` and `.planning/milestones/v1.0-REQUIREMENTS.md`. [PR #21](https://github.com/paderinandrey/diffmate/pull/21) added Cursor compatibility. The crate version in `Cargo.toml` stays `0.1.0`.

## Next Milestone Goals

The [v1.3 and v1.4 features](ROADMAP.md#milestones) passed acceptance on 2026-12-31. No next milestone is planned.

### Out of Scope

These are the SPEC non-goals.

- Automatic reviews without a direct request or explicit opt-in for my own PRs. Manual review by itself never starts tracking.
- Team review requests alone never start tracking.
- Running the code under review (tests, builds, scripts, hooks) - the agent is read-only, which is part of the isolation guarantee.
- Submitting, approving, or requesting changes without my explicit action - publication always needs my action and a decision on every finding.
- A team bot - diffmate acts as me, on my machine, with my `gh` credentials.
- Editing a diff inside the terminal - editing happens in `$EDITOR`.
- Choosing the review language per PR - findings are written in English.

## Context

- Runtime: macOS only (launchd, `~/Library` paths), single user, my own `gh` auth. No server, no team features.
- Repo state after Phase 1: `diffmate review <url>` and `diffmate status` work end to end against live PRs (including a fork PR), with the isolation suite (REV-06 to REV-08) under `mise run test:e2e` and the fixture PRs in the private repo paderinandrey/diffmate-fixtures. Isolation was last proven on Claude CLI 2.1.311; rerun `mise run test:e2e` after a CLI upgrade.
- Accepted residual risk from Phase 1: tool-level confinement (an agent Read of a file outside the worktree or through a symlink) and `rules/CLAUDE.md` as an add-dir memory file have no direct control (01-11 coverage D6, accepted in Phase 1 UAT).
- How it works, in brief (SPEC.md governs every detail):
  - Every process (`review`, `watch`, `tui`) enqueues a job in SQLite (WAL mode). The one process holding the exclusive `flock` on `~/Library/Application Support/diffmate/runner.lock` is the runner: it performs recovery first, then executes the jobs it is responsible for.
  - A review run fetches the PR head and base into a diffmate-owned bare clone, makes a detached worktree under `~/Library/Caches/diffmate/runs/<run-id>/`, writes the agent's input files, and runs `grok -p` with isolation flags and a scrubbed environment. Output is validated against the full schema, normalized, and stored as the run and its draft.
  - Git is run by diffmate with a controlled environment: no global or system config, no inherited `GIT_*` variables, diffs with `--no-ext-diff --no-textconv`.
  - The agent never calls GitHub. Publication is a `publish` job with a stable publication ID, an immutable snapshot, markers in the review, a `sending` commit before the POST, reconciliation for `unknown` outcomes, and never an automatic second POST.
- Accepted MVP limitations (from SPEC.md): a review request that is removed and re-added between two polls is missed; processes that create their own process group are not guaranteed to be stopped; managed (policy) settings of the Claude CLI still apply, so isolation is proven by the slice 1 checks and not assumed.

## Constraints

- **Tech stack (locked, DEC-stack)**: Rust; Ratatui for the TUI; tokio for the queue and subprocesses; rusqlite with bundled SQLite for state; the `jsonschema` crate for output validation; GitHub access only through the `gh` CLI - fixed by SPEC.md "Stack" and the project owner.
- **Latest stable everywhere**: always the latest stable version of every crate, bundled SQLite, the Rust toolchain and edition, and all other tooling (`gh`, the Claude CLI, CI actions if any are ever added). Look the version up at the time of use. Never write a version from memory, and do not pin a version in planning documents - the scaffold `Cargo.toml` is only a `cargo init` placeholder to be re-checked when real work starts.
- **Platform**: macOS only, one user, launchd for the daily-use agent.
- **Required properties 1-9**: SPEC.md "Required properties" are hard invariants: revision per run, freshness check before publication, crash safety without duplicates, failures never reported as "no findings", publication only by my action, agent isolation, an existing pending review is never touched, a single mutating process, bounded retries after crashes. The v1.0 mapping is in `.planning/milestones/v1.0-REQUIREMENTS.md`.
- **Isolation**: the agent has Read, Grep, and Glob only, no network, no MCP servers, no instructions, imports, hooks, or plugins from the PR, no GitHub credentials. Whether the Claude CLI flags actually hold is established by checks in Phase 1.
- **Storage**: diffmate data lives only in its own directories; my working copies are never used (SPEC.md "Storage").
- **Output contract**: `schemas/review.schema.json` is validated locally with the full schema and JSON Schema draft 2020-12 whether or not the CLI accepts it; the `$schema` key is removed before the schema goes to `--json-schema`.
- **Configuration**: `~/.config/diffmate/config.toml` (poll interval, debounce, run timeout, `max_retries`).

<decisions>
## Locked Decisions

- **DEC-stack (LOCKED):** Rust. Ratatui for the TUI, tokio for the queue and subprocesses, rusqlite for state (bundled SQLite), `jsonschema` for output validation. GitHub access goes through the `gh` CLI. Source: SPEC.md "Stack". Scope: implementation language, TUI, async runtime and subprocesses, state storage, output validation, GitHub access. Not open to revision during planning or execution; a change needs an explicit decision from the owner and an update to SPEC.md first.
</decisions>

## Working Conventions

- **GSD in lightweight mode**: research and plan-checker only where a phase actually needs them; small items go through `gsd-quick`; TDD, diagnosis, and review are applied inside tasks; there is no second planning cycle.
- **Pull requests**: create with `gh pr create --assignee @me`. Right after creation, post a PR comment `@codex review` to request Codex review (for example `gh pr comment <number> --body "@codex review"`).
- **No agent attribution**: commit messages carry no `Co-Authored-By` trailer naming an agent, and PR bodies carry no "Generated with" footer, link, or badge.
- **Code comments**: none by default. A comment is allowed only for an external constraint the code cannot express (a third-party API quirk, a CLI or OS limitation). Design rationale goes to the PR description, not the code.
- **Language**: English for code, docs, and the agent's findings.

## Key Decisions

| Decision | Rationale | Outcome |
|----------|-----------|---------|
| Stack: Rust, Ratatui, tokio, rusqlite (bundled SQLite), `jsonschema`, `gh` CLI (DEC-stack) | Fixed by SPEC.md "Stack"; locked | Locked |
| SPEC.md is the source of truth; planning artifacts follow it | The SPEC carries the design and the exact "Done when" scenarios | Pending |
| Exactly five phases, one per SPEC delivery slice, in SPEC order; slices are not split or merged | Each slice ends with a scenario I can check by hand (owner instruction) | Pending |
| Phase success criteria are the slice's "Done when" items | Keeps verification identical to the SPEC (owner instruction) | Pending |
| Phase 1 opens with a spike on the agent contract | Isolation flags, the result envelope, and full-schema support through `--json-schema` are unproven until checked, and the agent contract depends on them | Good: the full schema works through `--json-schema` with no CLI schema file; the agent env is PATH, HOME, USER, LOGNAME |
| Requirement IDs are per-slice categories (REV, REL, QUE, PUB, OPS), decomposed from the five intel `REQ-*` entries | Planning tools track `CAT-NN` IDs; the decomposition adds no new scope beyond the SPEC | Pending |
| Latest stable versions of all libraries and tooling, looked up at the time of use | Owner instruction; avoids stale pins and memory-based versions | Pending |
| The agent PATH gets a git wrapper forcing `GIT_CONFIG_GLOBAL=/dev/null` and `GIT_CONFIG_NOSYSTEM=1`; the isolated tool set is Read, Grep, Glob, StructuredOutput, DeferredToolPlaceholder (owner decision A1) | The CLI's own git calls must not read global or system config; DeferredToolPlaceholder is inert | Good: proven by REV-08 (Phase 1) |
| Isolation items the CLI cannot exercise directly get substitute controls: a CLAUDE.md at the add-dir root and an open control without `--tools` and `--disable-slash-commands` (owner decision 2026-10-22, option a) | `rules/CLAUDE.md` and agents/commands/skills do not load even without isolation, so a direct control would be vacuous | Good: controls fire, isolated runs show nothing |
| `MIT-0` is an allowed license in `deny.toml` | It is MIT without the attribution clause; `borrow-or-share` (via `jsonschema`) uses it | Good |
| Phase 4 serves sync inside `tui` and keeps the latest review run | While `tui` holds the lock it runs a due sync, then reconcile or a newer publish, with no second POST. Queue and status join `kind = 'review'`. A missing marker stays `unknown` | Good: UAT 3/3 and verification passed |
| Phase 5 doctor is read-only and the launchd agent is documented, not committed | Five stdout lines, no lock and no migration. `docs/install.md` holds the plist example. The live plist stays in dotfiles. The reboot check is manual | Good: UAT passed |
| Phase 3 watch tracks a direct review request and notifies | A direct request becomes one automatic review and a Notification Center line. A give-up names the reason. SIGTERM requeues and does not notify | Good: UAT 2/2 and verification passed |
| Phase 2 live gate is the grok CLI | The owner replaced the leftover Claude LIVE-01 and LIVE-02 rows with five Grok checks. They passed on 2026-11-14 (nextest c3965e45). The ignored Claude isolation checks stay the slice 1 record | Good: phase 2 accepted 2026-11-14 |

## Evolution

This document evolves at phase transitions and milestone boundaries.

**After each phase transition**:
1. Requirements invalidated? Move to Out of Scope with the reason.
2. Requirements validated? Move to Validated with the phase reference.
3. New requirements emerged? Add to Active.
4. Decisions to log? Add to Key Decisions.
5. "What This Is" still accurate? Update if it drifted.

**After each milestone**:
1. Full review of all sections.
2. Core Value check - still the right priority?
3. Audit Out of Scope - reasons still valid?
4. Update Context with the current state.

---
*Last updated: 2026-12-31 after Phase 13*
