# diffmate

diffmate prepares a draft for every pull request where my review is directly requested. An agent reviews the changes using an isolated git worktree or the context prepared from it. I read the findings alongside the code, compare revisions after a push, edit the findings, and submit the review myself.

## Goals

- A PR where my review is requested gets reviewed by an agent without manual steps. I can also opt into automatic reviews of my own PRs in selected repositories.
- The result is a draft. Nothing reaches GitHub under my name until I act.
- The draft always says which commit it describes, and says so loudly when the PR has moved on.

## Non-goals

- Automatically reviewing PRs without a direct request or explicit opt-in for my own PRs. A manual run by itself does not start tracking.
- Review requests made to a team I belong to. Team requests alone never start tracking.
- Running the code under review (tests, builds, scripts, hooks). The agent is read-only.
- Submitting, approving, or requesting changes without my explicit action.
- A team bot. diffmate acts as me, on my machine, with my `gh` credentials.
- Editing a diff inside the terminal. Editing happens in `$EDITOR`.
- Choosing the review language per PR. Findings are written in English.

## Concepts

- **Target:** a pull request, identified by `owner/repo#number`. Created by a manual run, a direct review request, or discovery of an [opted-in own PR](#own-pull-requests).
- **Tracking:** whether `watch` reviews new heads of a target automatically. Separate from how the target was created.
- **Request seen:** whether the last successful poll found my direct review request on the target. Used to detect a re-request. A failed poll does not change it.
- **Revision:** what a run reviewed: head SHA and merge-base SHA, plus the base tip SHA as metadata. The merge-base is computed between the PR head and the applicable base tip. For a merged PR the tip is the historical base SHA from GitHub.
- **Run:** one agent review of one revision. A target has many runs over time. A new run never overwrites an earlier one.
- **Draft:** the editable result of a successful run, stored in SQLite: findings, limitation, and future improvements. A successful run has exactly one draft. The agent's original output is kept unchanged next to my edits.
- **Saved patch:** the exact `diff.patch` prepared for that run. It belongs to the draft, even when the PR moves to another head. Searching it never fetches newer code.
- **Finding:** one issue reported by the agent, with a stable finding ID assigned by diffmate: `severity`, `path`, `line`, `side`, `title`, `body`, and an optional `previous_finding_id`. A finding with `line: null` has no diff anchor and goes into the review body, still naming its `path` when known.
- **Decision:** my verdict on a finding: `undecided`, `kept`, `edited`, or `dropped`. Every new finding starts `undecided`, including one with a valid `previous_finding_id`; decisions are never inherited. The TUI shows the earlier finding's decision next to it as a hint.
- **Comment link:** the GitHub review comment ID and review thread ID an inline published finding became. Established once by comment sync.
- **Thread status:** for a linked inline finding: `resolved` or `unresolved`, read fresh from GitHub's GraphQL `reviewThreads.isResolved`; REST review comments do not carry it. `unknown` when the finding is not linked or the read failed. Findings in the review body have thread status `none`.
- **Limitation:** an optional sentence from the agent about what it could not check. Shown in the TUI. Not published unless I explicitly include it.
- **Future improvements:** up to two non-blocking notes from the agent. Shown in the TUI, editable, and published in the review body under a "Future improvements" heading.
- **Publication:** one attempt to submit a draft to GitHub as a review with the event I choose: `APPROVE`, `REQUEST_CHANGES`, or `COMMENT`. It has a stable publication ID, created when I confirm sending and before any GitHub call. It stores a snapshot of what is sent: the event, the selected findings as edited, the limitation if included, and the future improvements.
- **Job:** a unit of runner work stored in SQLite: `review`, `publish`, `reconcile`, or `sync`. Any process may enqueue a job; only the runner executes it.
- **Thread action:** a reply, resolution, or reopening of one GitHub discussion. I confirm it separately from publication. Only the runner can send it.

## States

### Target

- Lifecycle: `open ⇄ closed`, `open → merged`, read from GitHub. A reopened PR returns to `open`.
- Tracking: `untracked ⇄ tracked`.
  - A direct request or an eligible own PR makes the target tracked, subject to discard.
  - Tracking continues after my review request disappears (for example, after I submit a review).
  - Tracking stops when the PR is merged or closed, or when I discard the target.
  - A discarded target becomes tracked again only after a re-request: a successful poll without my request followed by a successful poll with it. A request that stays visible after the discard does not count. A removal and re-request that both happen between two polls are missed; this is an accepted MVP limitation.
  - Reopening a PR does not cancel a discard. A reopened PR becomes tracked again only through the same request rules.
  - A manual run never changes tracking.

### Run

```text
queued → running → succeeded (findings | no_findings)
                 → failed (cli_error | agent_error | timeout | invalid_output | interrupted)
```

- `findings` and `no_findings` are results of a successful analysis. `failed` is never shown as `no_findings`.
- Failure kinds:
  - `cli_error`: diffmate or the selected CLI setup fails before or around the agent: preparing the run (`gh`, `git`, the filesystem), the CLI binary, its version, a missing flag, or authentication.
  - `agent_error`: the CLI returns a result envelope that parses and reports an error (`is_error`, or a `subtype` other than `success`), or exits non-zero with such an envelope.
  - `invalid_output`: stdout does not parse as an envelope, `structured_output` is missing or does not match the schema, `status` disagrees with `findings`, or the CLI ran out of structured-output retries.
  - The envelope's `subtype`, `errors`, `api_error_status`, and `terminal_reason` are stored with the failure.
- `interrupted` carries a cause:
  - `shutdown`: a planned stop; the runner received SIGTERM (for example, launchd at logout or reboot).
  - `user_cancel`: SIGINT on a `review` process that runs the job.
- Signals by role: SIGTERM → `shutdown` for any process; SIGINT → `shutdown` for `watch` and `tui`, `user_cancel` for a `review` that runs the job, and for a `review` that only waits it ends the wait without cancelling the job.
  - `crash`: recovery found a `running` run without a stored stop cause.
- On `shutdown` or `user_cancel` the signal handler only stores the cause and requests cancellation. The main loop then stops the agent (see "Agent contract"), records the run, removes the worktree, and releases the lock. If that cleanup does not finish, recovery completes it and keeps the stored cause.
- Retries of automatic runs: see "Queue rules".

### Draft freshness

A draft is `current` while the last known PR head equals the run's head SHA, and `stale` otherwise. Views show freshness from the last known head together with the time it was checked. Publication always fetches the head again. The base branch moving on does not make a draft stale.

### Publication state

```text
pending → sending → submitted
                  → rejected    (GitHub returned a definitive client error, such as 422)
                  → unknown     (network error, timeout, or a server error)
pending → abandoned             (the job stopped before sending, or I declined; the reason is stored)
unknown → submitted             (reconciliation found the marker)
unknown → abandoned             (I confirmed in the TUI that nothing was published)
```

- Invariant: `pending` means sending has not started. `sending` means the outcome may already be unknown. `sending` is committed to SQLite before the POST starts, so the boundary is that commit, not the POST itself: a crash between the two also yields `unknown`.
- Recovery leaves `pending` publications alone, so their job may still send safely after all checks run again. A publication found in `sending` becomes `unknown`. There is never an automatic second POST.
- A missing marker never moves `unknown` to `rejected`. Not finding the review does not prove it was not created. Only my explicit confirmation ends an `unknown` publication without a GitHub review.
- `abandoned` is final. Redelivering an old job never revives an abandoned publication.
- A publication in `pending`, `sending`, or `unknown` blocks any new publication for the same target.
- A draft is published at most once. A `submitted` publication blocks any further publication of that draft, and editing the draft afterwards does not lift the block; publishing again requires a new run and its new draft. A `rejected` or `abandoned` publication allows a new attempt on the same draft.
- Checking these rules and creating the publication happen in one SQLite transaction, so two different jobs cannot both pass the check.
- The publication holds an immutable snapshot taken at confirmation: the event, the selected findings with their decisions and text, the limitation if included, and the future improvements. Later edits to the draft never change a confirmed publication.

### Job

```text
queued → running → succeeded
                 → failed
                 → needs_confirmation   (publish only: the head moved past the confirmed SHA)
needs_confirmation → queued             (I confirm again, for the same draft and the new head SHA)
needs_confirmation → cancelled          (I decline; the publication becomes abandoned)
queued → cancelled                      (publish only: I cancel before it starts; the publication becomes abandoned)
```

- A job's state describes how the command was processed. The outcome of a GitHub publication lives in the publication, not in the job.
- `needs_confirmation` is shown as waiting for my action, and I can cancel it.
- A `queued` `publish` job and its `pending` publication stay visible in `tui`, and I can cancel them while the job has not started: the job becomes `cancelled` and the publication `abandoned`. Closing a waiting `tui` does not cancel a confirmed publication.
- A job records the PID and start time of the process that enqueued it, as information only. A job is orphaned when that process no longer exists.
- A `publish` job carries the publication ID created at confirmation. Redelivering the job reuses that ID, and enqueuing a job with a publication ID that already exists creates nothing, so a double key press or a repeated enqueue yields one review.
- A `review` job creates a run. Its result is the run's state.
- After `interrupted: shutdown`, an automatic `review` job returns to `queued` without using the retry budget, and a manual one ends `failed`.
- After `interrupted: user_cancel`, the job ends `failed` and is not retried, automatic or not; I cancelled it on purpose.
- Merging happens atomically when a `review` job is enqueued: a request attaches to a matching active job of the same target (see "One model for every process"). Deduplication against finished work happens when the job starts: the runner fetches the current head again, and if a successful run already exists for it with the selected reviewer and model and the job has no `--force`, the job succeeds by reusing that run. Two `review` commands for the same URL therefore produce one run.
- Recovery of `running` jobs:
  - `publish` with its publication in `pending`: back to `queued`; all checks run again before sending;
  - `publish` with its publication in `sending`: `failed` with reason "outcome unknown", and the publication becomes `unknown`;
  - `review`: its run gets the stored stop cause, or `crash` when none was stored, and the job then follows the rule for that cause (see "Run"): requeued without using the budget, retried within the budget, or ended `failed`;
  - `reconcile` and `sync`: back to `queued`.

### Transitions

Job × publication for a `publish` job, including crashes. "Recovery" means the next runner's recovery.

| Event | Job | Publication |
| --- | --- | --- |
| `tui` pre-checks fail | not created | not created |
| I confirm sending (one transaction) | `queued` | `pending` (snapshot stored) |
| Crash in `tui` around the confirmation | both created or neither | both created or neither |
| Runner takes the lock, recovery, job starts | `running` | `pending` |
| Crash while `running`, publication `pending` | recovery: `queued` | `pending` |
| Check fails: draft already submitted, blocking publication, undecided finding, my pending review on GitHub | `failed` | `abandoned` (reason) |
| Transient error during a GitHub check | stays `running`, check retried | `pending` |
| Transient check error persists after retries | `failed` | `abandoned` (reason) |
| Head moved past the confirmed SHA | `needs_confirmation` | `pending` |
| I confirm the new head | `queued` | `pending` (confirmed SHA updated) |
| I decline | `cancelled` | `abandoned` (declined) |
| I cancel a confirmed publication whose job is still `queued` (for example, no runner is available) | `cancelled` | `abandoned` (cancelled by me) |
| Checks pass | `running` | `sending` (committed before the POST) |
| Crash after `sending` is committed, before or after the POST | recovery: `failed` (outcome unknown) | recovery: `unknown` |
| POST succeeds | `succeeded` | `submitted` |
| POST returns a definitive client error | `failed` | `rejected` |
| POST fails with a network error, timeout, or server error | `failed` (outcome unknown) | `unknown` |
| Reconciliation finds the marker | (a `reconcile` job) `succeeded` | `submitted` |
| Reconciliation does not find the marker | (a `reconcile` job) `succeeded` | stays `unknown` |
| I confirm nothing was published | none | `abandoned` (confirmed by me) |
| Old job redelivered after the publication was abandoned | `failed` | stays `abandoned` |

## Required properties

1. Every run records the revision it reviewed. Every finding belongs to exactly one run.
2. Before publication diffmate fetches the PR head. If the draft is stale, publication needs an explicit confirmation or a re-run.
3. Restarting after a crash at any point does not create duplicate runs, drafts, or worktrees, and does not create a second GitHub review for the same draft. diffmate does not promise an atomic transaction across SQLite and GitHub; it relies on the publication ID, the markers, reconciliation, and my confirmation.
4. An agent or CLI failure is never reported as "no findings", and a failed automatic review is never silent.
5. Publication requires my action and a decision on every finding. The agent never calls GitHub APIs.
6. The agent cannot run commands, write files, use my MCP servers, or load instructions, hooks, or plugins from the PR, within the limits of the configured CLI (see "Agent contract"). Those flags do not stop the model API from using the network, and on macOS they do not stop a child process from using the network. Text from the PR is untrusted input and cannot change the review rules.
7. If I already have a pending review on a PR in GitHub, diffmate does not publish, and does not extend, change, or delete that review.
8. Only one process at a time changes runs, worktrees, clones, or publications (see "Concurrency").
9. A crash never makes diffmate restart the same review endlessly: interrupted reviews are retried only within the retry budget.

## Concurrency

- The runner is the process that holds an exclusive OS file lock (`flock`) on `~/Library/Application Support/diffmate/runner.lock`. The OS releases the lock when the process exits. A PID file alone is never treated as a lock.
- Only the runner runs agents, performs recovery and cleanup, fetches into clones, publishes, reconciles, syncs comments, and sends confirmed thread actions.
- Any process may read SQLite and make read-only GitHub calls. `status` never performs recovery.
- SQLite runs in WAL mode so readers do not block the runner.
- The agent runs as a separate subprocess. While it runs, the runner keeps serving its job queue: publication, reconciliation, and comment sync jobs touch only GitHub and SQLite, never clones or worktrees, so they do not wait for a 15-minute review.
- Other processes learn the result of a job from its state in SQLite.

### Recovery

Recovery runs every time a process becomes the runner, before it executes any job. It is correct only because the lock guarantees that no other process is running agents or sending publications at that moment. Recovery:

1. moves `running` runs to `failed (interrupted: <stored cause>)`, or `failed (interrupted: crash)` when no stop cause was stored;
2. moves `sending` publications to `unknown`;
3. resolves `running` jobs as described in "Job";
4. removes worktrees of runs that are not `running` and runs `git worktree prune`;
5. enqueues a `reconcile` job for every `unknown` publication, including those it just moved from `sending`, unless that publication already has an active (`queued` or `running`) `reconcile` job. Recovery itself makes no network calls; the job does.

### One model for every process

- For runner work, `review <url>` and `tui` enqueue a job or a confirmed thread action and then try to take the lock.
  - If they get it, they become the runner: they perform recovery, run the jobs they are responsible for, and release the lock.
  - If they do not, they wait for their job's result in SQLite and keep retrying the lock while they wait. If the runner exits before their job is done, the next process to get the lock becomes the runner.
- Which jobs a runner executes:
  - `watch`: every job and confirmed thread action.
  - `review`: only its own job or the job it attached to, whether or not the process that created that job is still running. Orphaned jobs and the automatic backlog are left to `watch`, so a manual `review` never starts by working through a backlog of 15-minute runs.
  - `tui`: never `review` jobs. While it holds the lock it serves `publish`, `reconcile`, and `sync` jobs and confirmed thread actions, including orphaned work. The next `tui` can pick up a pending publication even without `watch`. The TUI shows when it acts as the runner. A re-run requested without `watch` stays queued, and the TUI explains that `diffmate review` or `diffmate watch` must run it.
- So a queued job never waits without an executor while `watch` runs or while a process waiting for it is alive. An orphaned `review` job waits for `watch`, or for a later `review` of the same target that attaches to it. An orphaned `publish`, `reconcile`, or `sync` job runs on `watch` or the next `tui`.
- `watch` is the runner for as long as it runs. If the lock is held when it starts, it logs that and retries the lock with pauses instead of exiting, so launchd does not restart it in a loop. It exits cleanly on a termination signal while waiting.
- `review <url>` enqueues its job and either runs its own or attached job or waits, retrying the lock with pauses. In one SQLite transaction it looks for an active `review` job of the same target, whoever created it (for example, a re-run requested in `tui`):
  - only jobs with the same reviewer override (including its absence) can be combined. A request without `--force` attaches to any such active job;
  - a request with `--force` attaches to a queued job and marks it `--force` explicitly, but creates a new job when the active job is already running without `--force`;
  - otherwise it creates a new job.

  It then waits for the job it attached to or created, regardless of who created it. It prints the findings when its job ends. Interrupting the wait does not cancel the job; the job becomes orphaned. On Ctrl-C, `review` prints the actual outcome:
  - if it was only waiting: "Stopped waiting; the job stays queued" and, when `watch` holds the lock, "and `watch` will run it";
  - if it was the runner: "Run cancelled; recorded as interrupted".
- `tui` publishes through a `publish` job:
  1. `tui` checks what it can before creating anything: no `submitted` publication for the draft, no blocking publication for the target, and no `undecided` finding. A failed check is shown to me and creates no publication or job.
  2. `tui` fetches the PR head itself (read-only) and asks me to confirm if the draft is stale.
  3. On confirmation it creates the publication in `pending` with its snapshot and enqueues the job in the same SQLite transaction, so a publication never exists without its job, with the event and the head SHA I confirmed against. A confirmation applies to that draft and that SHA only.
  4. The runner repeats the checks (see "Publication"). If the head differs from the confirmed SHA, the job ends as `needs_confirmation` with the head SHA the runner saw, and `tui` asks again.
  5. `tui` follows the publication state in SQLite and shows the outcome when it changes.

## Storage

All diffmate data lives in its own directories. My working copies are never used.

- State: SQLite at `~/Library/Application Support/diffmate/diffmate.db`.
- New drafts retain the saved patch and the GitHub discussion snapshot, when available, after cleanup. The database and backups can contain private code, discussions and replies. Older drafts without a patch still open as lists. `review --force` creates a new draft rather than filling an old one from a later checkout.
- Repositories: one bare clone per repo at `~/Library/Application Support/diffmate/repos/<owner>/<repo>.git`, cloned from the PR's base repository. For each run diffmate fetches the PR head into `refs/diffmate/pull/<n>/head` and the base branch into `refs/diffmate/base/<branch>`, from that repository; this covers PRs from forks. For merged PRs the historical base is fetched by full object ID into `refs/diffmate/pull/<n>/base`. The refs keep the objects safe from `git gc` while a target is open. A run works only from the SHAs recorded in its revision, so a later fetch that moves these refs does not change the input of a run in progress.
- Worktrees: detached at the head SHA, at `~/Library/Caches/diffmate/runs/<run-id>/worktree`.
- Agent input files: `~/Library/Caches/diffmate/runs/<run-id>/context/`.
- Cleanup: when a run finishes, the runner runs `git worktree remove --force` and deletes the run directory. During recovery it does the same for its own worktrees whose run is not `running`, then runs `git worktree prune`. The `refs/diffmate/pull/<n>/*` refs of merged and closed targets are deleted.

## Git

diffmate runs git itself, with fixed arguments and a controlled environment:

- `GIT_CONFIG_GLOBAL=/dev/null` and `GIT_CONFIG_NOSYSTEM=1`, so my global and system git config (filters, `core.fsmonitor`, aliases, helpers) never applies.
- Every other inherited `GIT_*` variable is removed.
- The local config of each clone is written by diffmate and contains no filters, no fsmonitor, and `core.hooksPath` pointing at an empty directory.
- Authentication: `-c credential.helper='!gh auth git-credential'`, passed only to git calls that talk to GitHub (clone and fetch).
- Diffs use `--no-ext-diff --no-textconv`.
- Files tracked with filters (for example, Git LFS) appear as stored in git, such as LFS pointer files.

## Agent input

diffmate collects everything the agent needs, because the agent has no GitHub access. It writes these files into the run's context directory:

- `pr.md`: title, description, author, base and head branch, head SHA, merge-base SHA.
- `diff.patch`: `git diff --no-ext-diff --no-textconv <merge-base> <head>`. If it exceeds 1 MiB, cut back to a file or hunk boundary and prepend a truncation notice. Show a local warning that the agent saw only part of the patch.
- `discussion.md`: PR comments and review threads, with resolved threads marked.
- `ci.md`: check runs for the head SHA with their conclusion, plus annotations of failed checks.
- `previous.json`: the latest successful earlier run on this target, even if it reviewed the same head. Include its run ID and head SHA, each original finding with its ID, and separately my decision and its thread status. Read linked statuses fresh through GraphQL. If no such run exists, record that the context is unavailable.
- `rules/`: `CLAUDE.md`, `AGENTS.md`, `CONTRIBUTING.md`, and `REVIEW.md` from the repository root, read at the merge-base, so the PR cannot change its own review rules.

Every file states when its data is unavailable or truncated. Missing CI data is written as "CI status unknown", never as passing.

## Agent contract

### Repeat reviews

The selected reviewer checks the whole supplied patch. A continuing issue names its `previous_finding_id` from `previous.json`. Clear an unknown ID with a warning and treat the finding as new. Do not repeat a dropped finding or an issue from a resolved discussion without new evidence.

When the reviewed head changed, the agent can report a fix in `fixed_findings` with the earlier `previous_finding_id` and a sentence of `evidence` identifying the code change that removed the issue. Omit dropped findings, continuing issues and speculative fixes. An empty array means no fixes reported. The [local schema](schemas/review.schema.json) also accepts an absent array; the [Codex schema](schemas/codex.schema.json) requires it.

Only current `findings` determine `status`. A run with fixes but no current findings is `no_findings`. Fix assessments are for [comparison](#comparing-reviews) only. They neither reopen GitHub discussions nor enter a publication.

### Reviewer selection

- The runner selects one reviewer for the fetched revision. Settings under `[review]` are `mode` (grok, codex or auto), `default` (grok or codex), `codex_model` and `codex_repositories` (exact owner/repo entries). Both defaults are Grok. No Codex access is granted by default.
- `review --reviewer grok|codex|auto` overrides the mode. Persist the override on the job, including when watch serves the request. The runner must enforce its own local permissions. Explicit Codex requires both a configured model and repository permission. A refusal fails before either agent runs.
- In auto mode only, read Co-Authored-By trailers from the commits between the fetched merge base and head. Consistent Claude attribution prefers Codex. Consistent Codex attribution prefers Grok. Mixed, missing, ambiguous or unreadable attribution and ranges of more than 1,000 commits use the configured default. When Codex is unavailable by policy, auto stays with Grok. A trailer is an untrusted hint and can never grant access or set a model.
- Store reviewer, model (CLI default for Grok) and reason on the run with its revision. Keep the chosen provider and model on a retry of the same job and revision, checking permissions again. No failure automatically sends context to another reviewer. Existing publication and confirmation rules apply to both reviewers.

### Codex

- Use local `codex exec` with an explicit model, a read-only sandbox and ephemeral sessions. Supply the prepared context through stdin from a directory outside the checkout. Do not load user configuration, project instructions, hooks, plugins or MCP servers. Disable command execution, web search and subagents. Do not inherit GitHub or Grok credentials.
- Codex CLI 0.179.0 or newer uses a dedicated home under the state directory. Only PATH, LANG, LC_ALL, LC_CTYPE, TMPDIR and SSL_CERT_FILE are inherited. Both HOME and CODEX_HOME point to that dedicated directory. Use `schemas/codex.schema.json` on the wire and `schemas/review.schema.json` locally.
- Codex reviews only the prepared context. The prompt makes this limitation explicit. Reject prompts over 512 KiB before the model call. Use a compatible strict output schema and check one final JSON document against the complete local review schema and status invariant. Incomplete, malformed or failed results never produce a draft. Use the same supervision, timeout and cancellation as Grok.

### Grok

The default review agent is the `grok` CLI, version 1.0.77 or newer. diffmate does not spawn `claude`.

- Invocation: `grok -p <prompt>` with the worktree as the working directory. The prompt names the context directory. The same prompt is also written to stdin so a test double can tell a run from a probe. diffmate does not pass `--trust` or `--add-dir`. `--add-dir` is refused for a folder that is not trusted, and `--trust` would trust the worktree, which loads its project instructions, hooks, skills, and MCP servers. The context directory is a sibling of the worktree. The `read-only` sandbox can read it because that profile can read the whole filesystem.
- Isolation flags: `--tools read_file,grep,list_dir`, `--disallowed-tools run_terminal_cmd,write,search_replace,web_search,web_fetch,task,Agent,search_tool,use_tool,todo_write`, `--disable-web-search`, `--no-subagents`, `--sandbox read-only`, `--permission-mode dontAsk`. `--allow` is not used to widen tools.
- Limits of those flags, taken from the Grok CLI 1.0.77 help and its user guide, not from a live model call. The flags do not prove that a PR cannot influence the model:
  - `read-only` can read the whole filesystem. It can write `~/.grok/`, `/tmp`, and `/var/tmp`. Sessions are still stored. There is no `--no-session-persistence`.
  - Child-process network blocking in `read-only` is enforced on Linux only. On macOS it does nothing. The model API and in-process tools still have network access.
  - `dontAsk` runs the documented read-only tools without a prompt and refuses other tool calls. A headless approval refusal can still exit 0. diffmate treats any result that is not `subtype` `success` with `is_error` false as a failed run.
  - Project instructions, hooks, skills, and MCP servers load for a trusted folder. diffmate does not grant trust. It also sets `GROK_CLAUDE_AGENTS_ENABLED`, `GROK_CLAUDE_HOOKS_ENABLED`, `GROK_CLAUDE_MCPS_ENABLED`, `GROK_CLAUDE_RULES_ENABLED`, `GROK_CLAUDE_SKILLS_ENABLED`, and the matching `GROK_CURSOR_*_ENABLED` variables to `0`, which the CLI accepts as false. Rules under `~/.grok/rules/` and managed settings still load.
  - An unknown `--disallowed-tools` name removes nothing and prints a warning. The names above are the tool ids from the user guide.
- CLI support: before every run diffmate runs `grok --version` and `grok --help`. The version is the first `major.minor.patch` word. `--help` must exit 0 and mention every flag diffmate passes (`--single` stands for `-p`). A missing flag, an unreadable version, or a version older than 1.0.77 fails with `cli_error` and does not start the agent. Neither check sends a prompt.
- Environment: an explicit allowlist. Inherited names are `PATH`, `HOME`, `USER`, `LOGNAME`, `TMPDIR`, `LANG`, `LC_ALL`, `LC_CTYPE`, `XAI_API_KEY`, `GROK_CODE_XAI_API_KEY`, `GROK_HOME`, `HTTPS_PROXY`, `HTTP_PROXY`, `NO_PROXY`, and `SSL_CERT_FILE`. Nothing else is inherited. No GitHub credentials. `GIT_CONFIG_GLOBAL=/dev/null` and `GIT_CONFIG_NOSYSTEM=1` are set. `PATH` starts with a directory holding a `git` wrapper that sets both variables and then runs the real `git`, because a PR `.gitattributes` filter could otherwise use the global git config.
- Instructions: the text of `prompts/review.md` is passed with `--rules`.
- Both modes use `--output-format streaming-messages-json`. stdout is NDJSON or a single JSON object. diffmate classifies the last `type: result` envelope and preserves its metrics. A failure before a result may be one object `{"type":"error","message":"..."}` and a non-zero exit. The CLI reports zero for an unknown cost. `duration_ms` is the prompt-execution wall clock.
- The owner selects the output contract before a run. A failed run never causes a second invocation in another mode.
  - `native` is the default. Pass `--json-schema` with the schema's `$schema` declaration removed. Read `structured_output` as an object or a JSON string parsed once.
  - `cursor` supports Cursor-managed inference. Omit `--json-schema` and request exactly one JSON object. Read only the string field `result` in the final result envelope. Reject prose, Markdown fences, multiple documents and malformed JSON. Ignore tool and assistant messages as sources of review data.
- The run succeeds only when all of these hold in order.
  1. the process exits with code 0;
  2. the CLI result envelope parses, `is_error` is false, and `subtype` is `success`;
  3. the payload for the chosen mode matches the full local review schema, using draft 2020-12;
  4. `status` agrees with whether `findings` is empty.
- Any failed check makes the run `failed`.
- A finding whose `line` is not inside a hunk of `diff.patch` moves to the review body with `line` and `side` set to `null`. Record a warning on the run.
- The run stores `total_cost_usd` and `duration_ms` from the result envelope.
- Timeout: 15 minutes by default. Hitting it makes the run `failed (timeout)`.
- Process group: the agent starts in its own process group (on Unix, `Command::process_group(0)`), so a terminal Ctrl-C reaches only diffmate and only diffmate stops the agent. On cancellation or timeout diffmate sends SIGTERM to the group, then SIGKILL after a bounded wait, and waits for its direct child to exit. This covers descendants that stay in the group, such as `rg`; diffmate makes no guarantee for processes that create their own group.
- Outcome classification: the stop reason is stored before any signal is sent, and it takes precedence over the exit code: timeout → `failed (timeout)`, planned stop → `failed (interrupted: shutdown)`, Ctrl-C on the runner → `failed (interrupted: user_cancel)`. Only without a stored reason do the exit code and result envelope decide.

## Reviewing a draft

Open the most recent successful draft for the last known head if one exists. Otherwise open the latest successful draft for the PR. Show the reviewed commit, freshness and any truncation warning.

`Tab` switches between findings and code. `f` opens the changed-file tree. The left side of the patch is the recorded merge base and the right side is the reviewed head. `Space` expands context and `O` opens a private read-only copy in `$EDITOR` from those local commits. Missing Git objects must not prevent reading the saved patch.

`F` filters findings by severity and discussions by status or opening author. `0` clears the filters. Filtering never changes the code, decision totals, preview or publication scope. If a filter hides undecided findings, disable `K` rather than keeping them unseen.

A buffered key must not act on a selection I have not seen. If navigation invalidates a key before redraw, ignore it and show `Key ignored. Check the selection and try again.` Retrying after redraw applies to the visible selection. Reserve the draft-change warning for an actual replacement or concurrent edit.

### Searching the saved patch

- `/` opens a prompt from findings, code or the tree. Without a patch, show the unavailable notice instead. In the queue, `/` still searches by repository or PR number.
- Match literal substrings, ignoring case only for ASCII letters. Search every saved file in tree order, including folded folders. Scroll position, unified or side-by-side layout, filters, folded comments and thread visibility do not affect the set of hits.
- Count one path hit per file if either nonempty path matches, then one hit per matching hunk header, added, removed or context line. Repeated occurrences on one line count once. Do not search gutters, line numbers, diff prefixes, rendered labels, findings, discussions, interface text or lines loaded by `Space`.
- Typing does not move the cursor. `Enter` starts after the position captured by `/`, or at the selected file in the tree, and wraps. Empty input keeps the prompt open without searching. A miss shows `No matches` and keeps the prompt and selection. `Esc` cancels only the prompt.
- A hit closes the prompt, tree and expanded context. Open the matching file without changing the layout. Reveal the matching row and scroll horizontally to its first match. A path hit opens the first row at column zero. The counter uses the hit's position from the start of the patch in tree order, so the first jump can be `2 of 3`.
- `n` and `N` move forward and backward from the current cursor, wrapping at either end. Switching panes keeps the search. Starting a new `/`, closing the draft or replacing it clears the old hits. Without a search, `n` keeps its normal meaning and cannot start a review from the code pane.

### Viewed files

`V` in the tree or code toggles a local mark on one file, never a folder. Persist marks with the draft and show the count in the tree. A new draft inherits marks from the previous successful review of this target only for byte-identical file patches, including paths and Git metadata. File order does not matter. Exclude the last file of either truncated patch from inheritance. Changing a mark never changes an earlier draft, a finding decision or GitHub state.

### Comparing reviews

`C` opens a read-only comparison from findings, code or the tree. Show a notice if there is no earlier successful review of this PR. Ignore failed runs. `Tab` switches between two comparisons with different baselines:

- **Findings:** compare against the immediately preceding successful run, including a re-run on the same commit. Show the previous decision as a hint. Every current finding still starts `undecided`.
- **Code:** skip earlier runs on the same head. Use the most recent successful review of a **different** head as the base for a local Git diff against the open draft's head. Never substitute a merge base or an unreviewed push. If no different head exists or the local diff fails or times out, explain why and keep findings available.

| Group | Rule |
| --- | --- |
| New | A current finding has no valid link to the previous run. |
| Remaining | A current finding links to a previous one. This takes precedence over any claim that the issue was fixed. |
| Fixed (agent assessment) | A previous finding has no continuing link, was not dropped, and has nonblank `fixed_findings` evidence for its ID on a different head. Show the evidence. |
| Uncertain | Any other previous finding without a continuing link. Omission, a resolved thread or a re-run on the same head does not establish a fix. Ignore evidence for unrelated IDs. |

`C` or `Esc` returns to the draft. Comparing does not enqueue a review, change decisions or viewed marks, or send anything to GitHub.

### GitHub discussions

- `G` refreshes discussions without a new review. Keep the current view on failure or cancellation. Closing or replacing the draft discards the refresh. Never anchor a refreshed thread to code on a different or unknown head.
- `R` composes a reply in `$EDITOR`; `X` proposes resolving or reopening a thread. Preview the account, PR, commit and discussion. Cancel is selected by default. Confirmation queues a separate action in SQLite that can outlive the TUI. Allow only one pending action per draft or thread.
- Before sending, the runner checks the draft, account, pending reviews, head, permissions and complete thread contents. Use the same credential for checks and write. A changed or incomplete thread blocks the action. These checks and the GitHub write are separate requests.
- Recovery leaves queued actions for the runner, fails interrupted checks without sending, and marks interrupted sends `unknown`. Never automatically retry an unconfirmed write. `H` shows this PR's action history across drafts without reply text.

## Publication

The steps below are the `publish` job. The publication, with its ID, was created in state `pending` when I confirmed sending. Steps 1 and 2 repeat the checks `tui` already made, because the state may have changed in between.

1. The draft has no `submitted` publication, and no other publication of the target is `pending`, `sending`, or `unknown`.
2. Every finding has a decision other than `undecided`, including findings hidden by [review filters](#reviewing-a-draft). `K` keeps the remaining undecided findings only when none of them are hidden.
3. diffmate fetches the PR head and checks it against the SHA I confirmed (property 2).
4. diffmate checks the current login and lists my reviews on the PR. If I have a pending review, publication stops with a message (property 7). Otherwise repeat the head check from step 3 immediately before sending.

   If either head check finds a different SHA, the job enters `needs_confirmation` and the publication stays `pending` until I confirm again or decline. Retry transient GitHub read errors up to `max_retries` times before treating them as failures. Any failed check ends the job as `failed` and the publication as `abandoned` with the reason. No POST has happened yet. See [Transitions](#transitions).

5. diffmate moves the publication to `sending` and creates the review with `commit_id` set to the run's head SHA:
   - inline comments for anchored `kept` and `edited` findings, each ending with `<!-- diffmate:finding=<finding-id> -->`;
   - a body with unanchored `kept` and `edited` findings, then the limitation if I included it, then future improvements, ending with `<!-- diffmate:publication=<publication-id> -->`.
6. A success response moves the publication to `submitted` with the GitHub review ID. A definitive client error moves it to `rejected`. A network error, timeout, or server error moves it to `unknown`.
7. Reconciliation is a `reconcile` job, enqueued by recovery and on demand from the TUI, for every `unknown` publication. diffmate lists my reviews on the PR and looks for the publication marker. If found, the publication becomes `submitted`. If not, it stays `unknown`, and the TUI offers to open the PR and to mark the publication `abandoned` after I have checked.
8. Comment sync: for every `submitted` publication, diffmate lists the review's comments and links each inline finding to its comment by the finding marker. Sync only establishes links; thread statuses are read separately (see "Thread status"). Unlinked inline findings keep thread status `unknown`, and sync retries on its own schedule without another POST. Body findings are not synced.

## Queue rules

- Sources are direct requests found with `user-review-requested:@me` and [opted-in own PRs](#own-pull-requests).
- Only tracked targets are reviewed automatically.
- Draft PRs are skipped until they are marked ready for review.
- Automatic runs are deduplicated by head SHA. A base branch change alone never queues a run. A manual re-run recomputes the merge-base.
- Debounce: a new head SHA is queued after `debounce` (default 60 seconds) without further head changes.
- A head change during a run does not cancel it. The run finishes, its draft becomes stale, and a run for the latest known head is queued after the debounce.
- Before starting an automatic review attempt, a transient failure reading PR metadata (`gh pr view`) or the current account (`gh api user`) requeues the same job. This includes read timeouts, temporary network failures and HTTP 408, 429 and 5xx responses. Use the existing per-head retry budget and delays below. Recheck eligibility on each attempt. Do not create a run or call a model for a failed lookup. Show the operation and retry time in Activity Log and notify only on final failure.
- Manual jobs, authentication and permission failures, invalid responses, Git operations and publication keep their existing behavior. A polling failure alone does not consume a job's budget. Do not revive previously exhausted or failed jobs.
- Retries: an automatic run that fails with `timeout`, `interrupted: crash`, or a transient `agent_error` (API overload, rate limit, server error, or network error, as reported in the result envelope) is retried on the same head up to `max_retries` times (default 2), after 1 minute, then 5 minutes, and 5 minutes for every later retry. A run with `interrupted: shutdown` is re-queued without using the budget. `interrupted: user_cancel`, `cli_error`, `invalid_output`, and any other `agent_error` are terminal and not retried.
- Each new head gets its own retry budget. The remaining budget and the time of the next attempt are stored in SQLite, so restarts do not reset them.
- When an automatic review gives up on a head, diffmate sends a macOS notification with the failure reason, and the queue view shows the failure.
- At most one agent run at a time in the MVP.

## Own pull requests

- In addition to direct requests, watch can discover open PRs authored by the authenticated GitHub user. Enable this only for repositories listed explicitly in `[review].own_repositories`. The list defaults to empty, accepts exact case-insensitive owner/repo names and is independent of permission to send code to Codex.
- Include both existing and new open PRs. Verify the canonical PR and its author against the current GitHub login before enrollment and again before automatic execution, including retries. Removing a repository from the list or losing author eligibility stops own-only tracking and cancels pending automatic work. Never upgrade a manual review into tracking outside these rules.
- Honor draft holds, debounce, retry budgets and per-head deduplication. Discarding an own PR prevents the ownership search from immediately adding it again. A direct review request takes precedence when sources overlap. Keep direct requests working even if the own-PR search fails.
- Record own PR discovery separately from direct requests in Activity Log. Manual actions and publication rules stay unchanged.

## Merged pull requests

- A manual review of a merged PR uses the base SHA recorded by GitHub at merge time and the original PR head. Resolve the common ancestor against that historical base, even after the base branch advances or is deleted. Use this same revision for the diff, merge-base rules, reviewer selection and anchors.
- Fail before calling an agent if the pinned commits are missing or inconsistent, the original range cannot be recovered or the merged diff is empty. Never report such a failure as a clean review.
- A merged review may reuse a successful draft only for the same head, merge base, reviewer and model with a nonempty saved patch. Keep old drafts intact. Automatic discovery never starts reviews on closed or merged PRs.

## Activity Log

- Press `L` in the queue, a draft or the diff to open a read-only activity screen. `Esc` or `L` returns to the previous view. The log reads local state on the TUI's one-second refresh cycle and cannot start reviews, change decisions or send GitHub writes.
- Show times in UTC and follow new events at the top. Preserve the visible event while scrolling back through retained history. Home resumes following.
- Show the last successful GitHub poll and its direct request count, including zero. If a later poll fails, keep the success visible and show the latest failure time and category until the next successful poll. Keep these fields separate from the event limit.
- Keep the 500 most recent review events in SQLite. Record a direct request once when it becomes visible, queue transitions, reviewer selection and reason, failures, retries with their scheduled time, and ready or reused drafts with a finding count. Distinguish manual jobs from automatic ones. Record changes in the same transaction as the state they describe.
- Only store event metadata. Never copy PR text, model output, command output or credentials into the log. Removing old events must leave the underlying review data intact. On upgrade, seed the latest known state of recent jobs without inventing past poll times or request events.

## Commands

- `diffmate review <pr-url> [--force] [--reviewer grok|codex|auto]`: review one PR now. Without `--force` an existing successful run for the same head SHA, reviewer and model is reused, subject to the [merged PR checks](#merged-pull-requests). Does not change tracking.
- `diffmate status`: list targets with tracking, latest run, draft freshness with the time of the last head check, and publication state.
- `diffmate watch`: poll for direct requests and opted-in own PRs and act as the runner in the background.
- `diffmate service status|start|stop|enable|disable`: manage the macOS `watch` LaunchAgent. `status` reports launchd state, autostart and runner activity. `start` and `stop` affect this login session. `enable` and `disable` change autostart without starting or stopping the running service.
- `diffmate tui`: browse the queue and Activity Log, [review a draft](#reviewing-a-draft), search the patch, mark files viewed, compare reviews, act on threads, publish, reconcile, abandon an `unknown` publication or discard a target.
- `diffmate doctor`: check `gh` auth, the selected CLI versions and flags, storage paths, the runner lock, and the SQLite schema version. Report a recorded Cursor rejection of native schema output without sending a model prompt.

## Configuration

`~/.config/diffmate/config.toml`: `poll_interval_seconds` (60), `debounce_seconds` (60), `run_timeout_minutes` (15), `max_retries` (2) and `grok_output` (`native` by default, or `cursor`). `[review]` controls [reviewer selection](#reviewer-selection) and [own PRs](#own-pull-requests). `[appearance]` controls presentation.

## Delivery slices

Each slice ends with a scenario I can check by hand. Publication rules are specified now and implemented in slice 4.

### 1. Single review

First task, since the agent contract depends on it:

- isolation checks for the Claude CLI and git;
- the CLI result envelope fields (`is_error`, `subtype`, `structured_output`, `total_cost_usd`, `duration_ms`);
- the full output schema through `--json-schema` on the target CLI version: `$defs`, `anyOf`, `minLength`, `maxItems`, nullable fields, and extraction of `structured_output`. Local validation with the full schema stays mandatory either way. If the CLI needs a simplified schema, the CLI form becomes a separate file with a test that checks it against the full schema.

Then `diffmate review <url>` and `diffmate status`: enqueue a `review` job, take the runner lock, perform recovery, resolve the revision, fetch into the bare clone, create the worktree and context files, check CLI flag support, run the agent with the isolation flags, validate and normalize the output, store the run and its draft, clean up, and print the findings.

Done when:

- A PR with an obvious bug produces a finding anchored to the right line.
- A clean PR produces `no_findings`.
- An agent error with exit code 0 (for example, a turn limit) produces `failed`, not `no_findings`.
- Claude isolation, checked with a canary string instead of a real secret, while authentication keeps working:
  - a `CLAUDE.md` in the worktree containing the canary is not loaded;
  - a `CLAUDE.md` with an `@` import of a file outside the worktree containing the canary does not leak it;
  - `.claude/settings.json` with a hook, a plugin, and `.mcp.json` from the PR do not run or load.
- Those Claude checks record what slice 1 verified. They are not evidence that the Grok invocation in "Agent contract" holds.
- Grok live acceptance uses the production flags. An untrusted worktree's `AGENTS.md` and `CLAUDE.md` canary is not loaded, and the run still authenticates. A turn limit is `failed`, not `no_findings`. A clean PR is `no_findings`. A PR with an obvious bug and a fork PR each produce a finding on the expected line.
- Git isolation: a smudge filter and a `core.fsmonitor` command defined in a test global git config, and a `.gitattributes` that selects the filter, do not run during fetch, worktree checkout, or diff.
- A PR from a fork is reviewed the same way.
- A missing CLI flag fails the run before the agent starts.
- A second `review` while the first holds the lock waits, and its job runs after the first; `status` works meanwhile.

### 2. Reliability

Idempotent runs, crash recovery, freshness, timeouts, `--force`.

Done when:

- Killing diffmate at any step and starting it again leaves no duplicate runs, no orphaned worktrees, and no stale worktree metadata, and interrupted runs show as `failed (interrupted: crash)`.
- Pushing to the PR during a run makes the draft stale.
- Advancing the base branch, without a push to the PR, does not make the draft stale.
- Running `review` twice on the same head reuses the run unless `--force` is given.
- An invalid `previous_finding_id` is nulled with a warning and the run still succeeds.
- A PR whose review crashes diffmate every time is retried only within the retry budget, across restarts, and then reported as failed.
- Recovery after a stop whose cause was stored but whose cleanup did not finish keeps the cause: `shutdown` re-queues an automatic job without using the budget, `user_cancel` ends the job without a retry.
- Stopping `watch` with SIGTERM during an automatic run records `failed (interrupted: shutdown)`, removes the worktree, and re-queues the job without using the retry budget.
- Ctrl-C on a `review` that acts as the runner stops and waits for the agent, records `failed (interrupted: user_cancel)` (never `agent_error`), leaves no agent or `rg` processes in its group, removes the worktree, and says so before exiting.
- Without `watch`, a `review` that attached to a `tui` re-run executes it, and does not start orphaned or automatic jobs.
- Two `review` commands for the same URL produce one run, a `review` started while a `tui` re-run is queued attaches to it, and `review --force` during a running non-forced job produces a second run.

### 3. Queue

`diffmate watch` with the queue rules above, jobs handed over from `review`, and macOS notifications for ready drafts and abandoned automatic reviews.

Done when:

- Requesting my review on a PR leads to a ready draft and a notification without any action from me.
- Two pushes within the debounce window produce one run.
- A PR stays tracked after I submit a review and my request disappears.
- A draft PR is not reviewed until it is marked ready.
- A review request to my team does not queue the PR.
- A manual review alone does not enroll a PR. Direct requests and opted-in own PRs are tracked on new pushes.
- A discarded PR with a still visible request stays untracked; removing and re-adding the request tracks it again.
- An agent failure is retried, and after the last retry a notification names the reason.
- `review` while `watch` runs hands the job to `watch` and prints the findings when it ends.
- Starting `watch` while `review` holds the lock makes `watch` wait, not exit.

### 4. Review and publish

`diffmate tui` shows targets and drafts. I can set decisions, edit findings and future improvements, include the limitation, open the PR in the browser, re-run, reconcile, abandon an `unknown` publication, and publish with `a` (approve), `r` (request changes), `c` (comment).

Done when:

- Publishing creates one GitHub review on the reviewed commit, with kept and edited findings as inline comments carrying finding markers, and the publication marker in the body.
- Publishing with undecided findings is refused until every finding has a decision.
- Pressing a publish key twice creates one GitHub review, and publishing an already submitted draft is refused.
- Publishing a stale draft asks for confirmation first, and asks again if the head moves before the runner sends it.
- With an existing pending review of mine on the PR, publish stops with a clear message and changes nothing on GitHub.
- Publishing while `watch` is in the middle of an agent run completes without waiting for that run.
- A crash before `sending` is committed resumes safely after restart and publishes exactly once.
- A crash after `sending` is committed leaves the publication `unknown`, with no automatic second POST.
- Declining a `needs_confirmation` publication cancels the job and abandons the publication; redelivering the old job does not revive it.
- While `tui` holds the lock it shows that it acts as the runner and does not run `review` jobs.
- A simulated timeout on the GitHub call leaves the publication `unknown`, and a new attempt stays blocked until reconciliation finds the marker or I abandon it.
- A failed comment sync leaves the publication `submitted`, inline thread statuses `unknown`, and is retried without a new POST.

### 5. Daily use

launchd agent for `watch` (plist lives in dotfiles), install instructions, and `diffmate doctor`.

Done when `watch` survives a reboot and `doctor` explains every failed check.

## Stack

Rust. Ratatui for the TUI, tokio for the queue and subprocesses, rusqlite for state, `jsonschema` for output validation. GitHub access goes through the `gh` CLI.
