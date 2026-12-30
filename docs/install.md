# Install

`diffmate watch` runs as a GUI launchd agent. The live plist stays in
dotfiles at `~/Library/LaunchAgents/dev.diffmate.watch.plist`. This
repository does not commit that plist or a README.

## Binary

`ProgramArguments` is the absolute path of `~/.local/bin/diffmate` and
then the argument `watch`. launchd does not expand a tilde. A tilde in
`ProgramArguments` was measured as exit 78.

```text
mise run build
cp target/release/diffmate ~/.local/bin/diffmate
```

## Log directory

Before the first bootstrap, create the log directory. If that directory
already exists, `chmod 0700` it. launchd creates a missing parent mode
0755 or 0744 and the log files mode 0644 even when `Umask` is the string
0077.

```text
mkdir -p -m 0700 ~/Library/Logs/diffmate
chmod 0700 ~/Library/Logs/diffmate
```

## Agent

Replace every `/Users/YOU` with the output of `echo $HOME`. On this
machine that home is `/Users/apaderin`. `PATH` is the directories from
`which git`, `which gh`, and `which grok`, duplicates removed, then
`/usr/bin:/bin:/usr/sbin:/sbin`. Do not copy the full shell `PATH`. Do
not put a token in the plist. The machine `PATH` written with an
absolute home is
`/opt/homebrew/bin:/Users/apaderin/.grok/bin:/Users/apaderin/.local/bin:/usr/bin:/bin:/usr/sbin:/sbin`.
A plist integer umask is decimal, so the example uses the string 0077.
The integer form was measured as umask 0115.

The keys are `Label` `dev.diffmate.watch`, `ProgramArguments`,
`EnvironmentVariables` with `PATH` only, `KeepAlive` true, `RunAtLoad`
true, `ThrottleInterval` integer 10, `Umask` the string 0077,
`StandardOutPath`, and `StandardErrorPath`. Do not add
`WorkingDirectory`, `ProcessType`, or any other key.

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>dev.diffmate.watch</string>
  <key>ProgramArguments</key>
  <array>
    <string>/Users/YOU/.local/bin/diffmate</string>
    <string>watch</string>
  </array>
  <key>EnvironmentVariables</key>
  <dict>
    <key>PATH</key>
    <string>/opt/homebrew/bin:/Users/YOU/.grok/bin:/Users/YOU/.local/bin:/usr/bin:/bin:/usr/sbin:/sbin</string>
  </dict>
  <key>KeepAlive</key>
  <true/>
  <key>RunAtLoad</key>
  <true/>
  <key>ThrottleInterval</key>
  <integer>10</integer>
  <key>Umask</key>
  <string>0077</string>
  <key>StandardOutPath</key>
  <string>/Users/YOU/Library/Logs/diffmate/watch.out.log</string>
  <key>StandardErrorPath</key>
  <string>/Users/YOU/Library/Logs/diffmate/watch.log</string>
</dict>
</plist>
```

The shell expands `$UID`. `$UID` must not appear inside the plist.

## Install

```text
launchctl bootstrap gui/$UID ~/Library/LaunchAgents/dev.diffmate.watch.plist
```

## Managing watch

`diffmate service status` shows the launchd state, PID, autostart setting,
last successful GitHub poll and running jobs. It reads local state without
starting `watch`, upgrading the database or contacting GitHub.

- `diffmate service stop` unloads the agent for this login session. Killing
  the process alone lets `KeepAlive` restart it.
- `diffmate service disable` prevents autostart on future logins. It does
  not stop a running agent. Use both commands to keep `watch` off.
- `diffmate service enable` restores autostart without starting the agent.
- `diffmate service start` starts the installed agent now. Enable it first
  if autostart is disabled.

These commands manage the macOS LaunchAgent, not a foreground `diffmate watch`.

## After login

The reboot check is manual. This phase does not reboot the machine.
After login, `diffmate doctor` prints `runner lock: ok — held by watch`
and exits 0. `watch` already waits for the runner lock instead of
exiting, and already exits 0 on SIGTERM, which is what `KeepAlive`
needs. The agent runs in the GUI session, not at the login window.

If `gh auth status` does not respond within five seconds, `diffmate doctor`
reports a timeout. It still shows the other checks and exits with an error.

`diffmate status` checks up to three PR heads at once. Each check has a
five-second timeout. If a check fails, the row shows the last known head
and its age, or `freshness unknown` if there is no stored head.

The TUI can publish a draft without `watch`. It releases the runner lock
when the ready publication, reconciliation, and sync jobs finish. Leave
the TUI open and start `diffmate watch` or `diffmate review <pr-url>`
to run a queued review; the TUI does not run review jobs.

On a narrow terminal, the queue shows tracking and draft freshness below
the list for the selected PR. Press Enter to read the draft. Use the arrow
keys to move between findings or scroll a long finding. Esc returns to the queue.

The draft shows the reviewed commit and the last known PR head. If the PR
returns to a previously reviewed commit, the TUI opens its most recent
successful draft. A warning appears when the diff exceeded 1 MiB and the
agent received only part of it. The warning stays local.

If another session changes the same finding or note while you edit, the
TUI keeps the other session's change and shows the path to your unsaved
edit in the cache directory.

Before sending a review, the runner allows five seconds per attempt to read
the PR head, the current login, and existing reviews. It checks the head
again immediately before sending. If the head changed, the confirmation
shows the PR, review event, reviewed commit, and when the new head was
observed. If a check still fails after its retries, the runner does not
send the review. If the send itself has an unknown outcome, check the PR
before abandoning the publication.

The five-second read timeout also applies to review request searches,
PR lookups, reconciliation, and comment sync. A search timeout leaves
tracking unchanged. A sync timeout schedules another attempt, and a
reconciliation timeout leaves the publication outcome unknown.

A search that reaches 1,000 results or skips malformed entries is incomplete.
Valid requests still count for tracking, but an omission from an incomplete
search cannot undo a discard. The Activity Log keeps the last complete poll.

### Automatic retries before review

If the automatic runner times out while reading a PR (`gh pr view`) or
checking its GitHub login (`gh api user`), it schedules another attempt
on the same job. Recognized network failures, HTTP 408, 429 and 5xx
responses follow the same rule. A failed lookup starts no model call
and leaves the runner free for other jobs.

By default, the first retry waits one minute and the second waits five
minutes. Further retries, if enabled, wait five minutes each. Lookups
and automatic runs share one retry budget per head. Set `max_retries = 0`
at the top of the configuration to disable retries for new budgets.
Restarting with a different value preserves each saved budget and the
time of its next attempt.

Each attempt checks eligibility again. A new head gets its own debounce
and budget. A discarded or closed PR stops, and a draft waits until ready.
Activity Log shows the failed operation and the next retry time. The
runner sends a failure notification only when it gives up.

Manual jobs and authorization errors keep their existing behavior.
A poll failure is checked on the next poll and uses no job retries.
The change adds no retries to GitHub writes and never resubmits old
failed jobs.

## Grok output

The default `grok_output = "native"` passes `--json-schema` to Grok and
validates `structured_output` locally. Cursor-managed inference can
advertise the flag in `grok --help` and reject it when a review starts.
If this happens, put the following line at the top of
`~/.config/diffmate/config.toml`, before `[appearance]` or any other table.

```toml
grok_output = "cursor"
```

Restart `watch` after saving the configuration. The runner serving the job
uses its own configuration. Run `diffmate doctor` to verify the selected
mode and CLI flags. It checks the last completed run for a recorded
schema rejection without prompting the model.

Cursor mode omits the native schema argument. It accepts exactly one
JSON document from the final successful result string. Both modes use
the same local schema and check that the status agrees with the findings.
Prose, fenced code blocks and multiple documents fail the review.
Switching modes does not change accounts, grant extra tools or retry
a failed review. To return to native output, remove the setting and
restart `watch`.

## Choosing a reviewer

Grok remains the default. To allow Codex for specific repositories, add
a `[review]` table to `~/.config/diffmate/config.toml`. Replace the sample
repository and model with ones you have approved. Each review can use
your account quota. There is no spending cap in diffmate.

```toml
[review]
mode = "auto"
default = "grok"
codex_model = "gpt-5.4"
codex_repositories = ["example/widgets"]
```

- `mode` accepts `grok`, `codex` or `auto`. The optional `default` for ambiguous
  authorship accepts `grok` or `codex`.
- Codex needs a model and an exact, case-insensitive repository entry.
  Wildcards are invalid. An explicit Codex request outside the list
  fails before either agent runs. Auto stays with Grok outside the list.
- Auto looks only at Git's `Co-Authored-By` trailers from the fetched
  merge base through the reviewed head. Consistent Claude attribution
  selects Codex. Codex attribution selects Grok. Missing or conflicting
  attribution, unknown co-authors and ranges above 1,000 commits use
  the default. Anyone who can write a commit message can influence
  this choice within the permitted repositories.
- A manual choice takes precedence. Jobs with different overrides stay
  separate. The runner uses its own settings, including when a request
  goes to a running `watch`. Restart it after editing the config.

```text
diffmate review https://github.com/example/widgets/pull/42 --reviewer codex
diffmate review https://github.com/example/widgets/pull/42 --reviewer grok
```

A successful review can be reused for the same head, reviewer and model.
Use `--force` for a fresh draft. Retries keep the original provider and
model and fail if Codex permission has been withdrawn. A model failure
never triggers a review by another provider. You can see the selection
in the review output, status and draft. Ordinary Grok runs keep the
existing display. GitHub publication still requires your confirmation.

### Codex setup and scope

Use Codex CLI 0.179.0 or newer. Include the directory containing `codex`
in the LaunchAgent PATH. Use a separate Codex home for this account.
Keep it free of instructions, skills and MCP configuration.

```sh
export CODEX_HOME="$HOME/Library/Application Support/diffmate/codex"
mkdir -p -m 700 "$CODEX_HOME"
codex login
diffmate doctor
```

`doctor` checks the CLI version and advertised flags when repositories
are configured. It does not check the login or call a model. The first
real run can still fail if the account lacks access to the chosen model.

Codex receives the prepared PR metadata, diff, discussion, CI, earlier
findings and merge-base rules over stdin. It cannot browse the checkout
for additional context. Inputs over 512 KiB after JSON encoding fail
before the model call. The CLI runs outside the checkout with an isolated
home, read-only sandbox and ephemeral sessions. Shell, web search, hooks,
plugins, apps and subagents are disabled. The model service still needs a
network connection. The [CLI schema](../schemas/codex.schema.json) requires
every property. The [local schema](../schemas/review.schema.json) also
checks anchor consistency before a draft can be saved.

## Appearance and navigation

Add this optional section at the end of `~/.config/diffmate/config.toml`.
These are the defaults. Restart the TUI or `watch` to load changes.

```toml
[appearance]
theme = "catppuccin-mocha"
icons = "nerd-font"
animations = true
notification_emoji = true
```

- Choose `catppuccin-mocha`, `tokyo-night`, or `system` for the terminal palette.
  Set a nonempty `NO_COLOR` to turn off colors.
- Select a Nerd Font in your terminal for `nerd-font`. If you see empty
  squares, use `unicode`, `emoji`, or `ascii`. `TERM=dumb` selects ASCII
  with colors and motion off.
- Set `animations = false` to use static activity icons and disable brief
  decision highlights. Set `notification_emoji = false` for plain macOS
  notification titles. These settings leave GitHub reviews unchanged.

Press `?` for keyboard shortcuts. In the queue, `/` searches the repository
label or PR number. Use the arrows to choose a match, Enter to select it,
or Esc to cancel. The queue also supports `j` and `k` for down and up.
`Home` and `End` jump to the first and last items.

In a draft, `k` keeps a finding. `[` and `]` jump between undecided
findings. The progress bar counts every decision, including dropped findings.
`No findings.` means the reviewer reported no issues. It does not mean
that CI passed.

`What wasn't checked` lists any limitation the reviewer reported.
The explanation is private by default (`Not in review`). Press `i` to
include it in the GitHub review (`Included in review`) or to remove it again.

Press `p` for a read-only preview of the review body and inline comments.
It omits dropped and undecided findings and hides the internal tracking
markers. Use the arrows, Page Up, Page Down, Home or End to scroll.

Esc returns to the draft. Once all decisions are made, `a` approves,
`r` requests changes and `c` comments. On a current draft these keys
start publication immediately. A stale draft still requires confirmation.

## Automatic review of your own PRs

Add `own_repositories` to the existing `[review]` table in
`~/.config/diffmate/config.toml`, then restart `watch`. The default is an
empty list. Use exact repository names. Matching ignores case.

```toml
[review]
own_repositories = ["example/widgets"]
```

- Enabling a repository includes **already open** PRs by your GitHub
  account and future PRs. Reviews can use model quota. Drafts wait until
  they are ready. The usual debounce, retry and deduplication rules apply.
- The watcher checks the canonical PR and its author against the current
  GitHub login. It checks again before running an automatic job. Removing
  a repository from this list and restarting the watcher stops pending
  automatic work that depended on ownership. The watcher still checks for
  closure so it can clean up fetched Git refs. Discarding an own PR keeps
  it out of the queue across subsequent pushes and reopens. A later
  direct request can restore tracking after an observed absence.
- `own_repositories` controls discovery. `codex_repositories` controls
  whether a review may go to Codex. Changing one list leaves the other
  intact. Direct requests keep their existing behavior and take precedence
  when both sources match.
- Activity Log marks your PRs as `Authored`. The direct request count
  excludes them. As with other reviews, publication requires your action.

## Reviewing a merged PR

Use `diffmate review <pr-url>` for a merged PR. diffmate fetches the PR
head and the historical base commit reported by GitHub. It computes the
common ancestor of those commits for the patch, reviewer selection and
repository rules. The current base branch can have moved or been deleted.

A cached draft is eligible only when its saved patch is nonempty and the
head, merge base, reviewer and model match. A previous empty result can be
corrected with a normal manual review. If the range cannot be verified or
the diff is empty, the review fails before sending context to a model.
The watcher does not start automatic reviews of merged PRs.

## Activity Log

Press `L` in the queue, draft or diff to follow reviews without opening a
second terminal. Press `Esc` or `L` again to return. Review and publication
shortcuts are inactive in this view.

- The header shows whether `watch` holds the runner lock, the time of the
  last successful GitHub search and the number of direct requests. If a
  later poll failed, its error stays visible until the next success.
- Newest events appear first. Use the arrows, `j` and `k` or Page Up and
  Page Down to scroll. End jumps to the oldest event. Home resumes
  following new events. All times are UTC.
- A direct request can wait for the PR to leave draft or for the next
  scheduled run. The log shows the chosen reviewer, selection reason,
  finding count, failure category and retry time when available.
  A manual review appears here too. [Own PR discovery](#automatic-review-of-your-own-prs)
  has an independent repository list.

The screen refreshes from SQLite every second. GitHub polling keeps its
own schedule. The last 500 review events survive restarts. Earlier jobs
start with one entry per job on upgrade. Polling history starts with the
first check by the updated watcher. View the actual draft for its findings
and limitations. No diff or review text is copied into the log.

## Interactive review

New reviews keep the exact patch sent to the agent, up to 1 MiB plus the
truncation notice. SQLite stores this patch and the GitHub thread snapshot
with the draft. They survive worktree cleanup and can include private code
and discussion text. Treat the database and its backups as private.

Open a draft with Enter. At 110 columns or more, the findings and the patch
appear together. On a smaller terminal, press Tab to switch panes. An older
draft without a saved patch still opens as a list. Run
`diffmate review <pr-url> --force` to create a new draft with a patch.

Press `f` from the draft or diff to browse changed files. The AI column
counts inline findings, including decided ones. Open GH counts unresolved
threads from the saved snapshot, including outdated threads. A question
mark means the snapshot was unavailable. Folder counts include all
descendants. At 100 columns or more the right pane shows a summary for
the selected file. The footer shows its path and any rename.

Use Up, Down, Page Up, Page Down, Home and End to move. Left collapses
a folder or moves to its parent. Right expands it or enters its first
child. Enter toggles a folder or opens a file at its first undecided
finding, then prefers an open discussion if visible. Esc, Tab or `f`
closes the tree without changing files. Review actions are disabled
inside the tree.

From a draft or diff, `{` and `}` jump between inline AI findings,
including decided ones. `t` and `T` jump to the next and previous
unresolved GitHub thread, revealing hidden threads. Both pairs follow
the diff across files and wrap at the ends. Detached threads keep their
labels. These commands read the snapshot without contacting GitHub.

### Reviewing another push

Press `V` on a file in the tree or in the code pane to toggle its viewed
mark. The tree shows an `x` and a count. Marks are local to the draft.
A new review carries a mark forward only if the file's saved patch,
including its paths and Git metadata, is byte-for-byte unchanged. The
last file of a truncated patch never carries a mark across reviews.

Press `C` in a draft, the tree or the diff to compare reviews. The
findings tab compares with the last successful review of this PR:

- **New** findings have no valid link to the previous review.
- **Remaining** findings link to an earlier finding. They still need a
  decision, even if you already decided on the earlier finding.
- **Fixed** shows the agent's explanation of the code change that fixed
  an earlier issue. A link to a continuing finding takes precedence.
- **Uncertain** means the issue was not repeated and there is no usable
  evidence of a fix. A dropped finding, a resolved discussion or another
  review of the same commit does not prove that the code changed.

Tab switches to the code changes between the previous **different**
reviewed commit and the open draft's commit. The comparison uses local
Git objects, never a newer unreviewed push. If a commit is unavailable,
you can still compare findings. Use `,` and `.` for files, arrows or
Page Up and Page Down to scroll, and `C` or Esc to go back. Nothing in
the comparison changes a decision or appears in the published review.

### Searching the saved patch

Press `/` in a draft, the tree or code. Type a literal query and press
Enter. Search covers paths, hunk headers and saved code lines, not expanded
context or discussions. Only ASCII letters ignore case. Use `n` and `N`
to move forward and back, wrapping in file-tree order. Esc cancels input.

### Review filters

Press `F` from the findings list, diff or file tree. Use Up or Down to
choose a field, then Left or Right to change its value. Home and End jump
to the first and last options. Page Up and Page Down move ten options.
Enter applies the selection. Esc discards it. Press `0` in the menu to
clear the pending choices, or outside the menu to reset immediately.

- **AI severity** limits the list and inline findings to high, medium
  or low. Older drafts without a patch can still use this filter.
- **GitHub status** selects open, resolved or outdated discussions.
  Outdated threads can be open or resolved.
- **GitHub author** matches the person who started the thread. All replies
  stay with the opening comment. Author and status apply together.

Filtering leaves the code and file paths visible. Tree counts and jumps
respect the selection. With a GitHub filter, the Matches column and
`t` / `T` include all matching discussions, even resolved ones. With
no GitHub filter they count and visit open threads. `G` refreshes the
data without clearing filters. Closing or replacing the draft resets them.

Decisions always refer to the original finding. The progress bar, preview
and submission cover the whole draft. If a filter hides undecided findings,
`K` is disabled until the filter is cleared or those findings are decided.

### Diff controls

| Key in the diff | Action |
| --- | --- |
| Tab or Esc | Return to findings |
| `f` | Browse the changed-file tree |
| `V` | Mark or unmark the selected file as viewed |
| `C` | Compare reviews and switch tabs with Tab |
| `/`, `n` / `N` | Search the saved patch, then move to the next or previous match |
| `F` / `0` | Open review filters or reset them |
| `{` / `}` | Previous or next inline AI finding |
| `t` / `T` | Next or previous open or filtered GitHub thread |
| Up / Down | Move between lines and inline comments, or scroll a long comment |
| Left / Right | Scroll code horizontally |
| Page Up / Page Down, Home / End | Move by page or jump to an end of the file |
| `,` / `.` | Previous or next file |
| `[` / `]` | Previous or next undecided finding |
| Enter | Expand or collapse the selected comment |
| `k` / `d` / `e` | Keep, drop or edit the selected AI finding |
| `v` | Toggle unified and side-by-side views. Below 76 columns the diff stays unified. |
| `g` | Hide or show GitHub threads |
| `G` | Refresh GitHub discussions for the open draft |
| `H` | View thread action history for this PR, including earlier drafts |
| `R` | Write a reply to the selected GitHub thread in `$EDITOR` |
| `X` | Preview Resolve for an open thread or Reopen for a resolved thread |
| Space | Toggle up to 30 lines of surrounding context |
| `O` | Open the source line in `$EDITOR` |
| `p` | Preview the review without sending |

The left side comes from the recorded merge base. The right side comes
from the reviewed head. Multiple findings can share an anchor. An
unanchored finding stays in the list. Return to the draft to publish.

A draft opens with the GitHub snapshot from the time of review. Press
`G` in the draft, diff or file tree to fetch the current threads, replies
and resolution states. This read uses `gh` and does not run the agent.
The refreshed view lasts until you close or replace the draft. Reopening
it restores the original snapshot. Press `Esc` to cancel. If the read
fails or times out after five seconds, the current view stays intact.

The refresh checks the PR head, updates draft freshness and recounts
open discussions. If the head differs from the reviewed commit, all
refreshed threads appear separately from the code. A newer head observation
or a replacement draft invalidates a pending refresh. Threads
without a verified side, line or matching head, including outdated threads,
appear separately at the end of the file. Threads outside the saved patch
appear after the first file. A snapshot can be unavailable or truncated.

Space and `O` use pinned commits in the local bare clone. If Git no longer
has those objects, the stored patch remains available. Expanded patches
and regular text files have a 2 MiB limit. `O` opens a private read-only
copy and removes it when the editor exits. Use a blocking editor command.
VS Code, Cursor, JetBrains IDEs, Vim, Nano and Emacs support jumping to
the selected line. Other editors receive the path.

Syntax highlighting uses the bundled syntect grammars. Unknown languages,
long lines and text beyond the highlighting budget remain readable in
plain text. Set `NO_COLOR=1` to disable syntax colors.

### Reply, resolve and reopen

Select a GitHub discussion in the diff. Use `t` to find an open thread.
To find a closed one, use `F`, choose resolved status and press Enter,
then `t`. If a saved thread has no GitHub ID, press `G` first.

Press uppercase `R` to compose a reply in a blocking `$EDITOR`. Save
and exit to preview the text. A blank reply cancels. Replies must be
plain UTF-8 text of at most 64 KiB. If validation fails, diffmate keeps
the private editor file and opens a scrollable view with the reason and
full recovery path. Use End to see the filename, then Esc to return. If
the editor deleted the file, diffmate reports this and sends nothing.
Uppercase `X` opens a confirmation
for the status change shown in the shortcut bar. Lowercase `x` still
opens the separate discard prompt from the draft list.

Check the PR, commit, account and selected conversation. Use Up, Down,
Page Up, Page Down, Home or End to scroll long previews. Cancel is
selected initially. Press Right and then Enter to confirm. Esc cancels.
These actions are separate from submitting the draft review.

The runner uses the same credential for all checks and the write. It
uses a configured environment token or asks the GitHub CLI for the active
account token. It checks `gh auth token --help` and disables automatic
refresh when that option is available. If the CLI cannot provide a
credential, the action stops before sending.

The runner checks the current account, pending reviews, PR head,
permission and thread contents before sending. A changed or incomplete
thread blocks the write. Use `G` to check the latest state. A confirmed
action is stored in SQLite with the reply and selected discussion. It
can run after the TUI closes. Only one action can be pending for a given
draft or thread. The TUI reloads discussions when it sees the action
succeed. A failed refresh does not undo a successful write.

Press `H` from the queue, draft or diff to see this PR’s action history,
newest first. Each result includes its action number, draft, account,
path and GitHub thread ID. The list includes earlier drafts and omits
reply text. Esc returns to the previous screen.

An interrupted or unconfirmed write is never retried automatically.
Check the thread on GitHub before deciding whether to try again. The
checks and the GitHub write are separate requests, so another user can
still update the thread between them.

## Update

Close older `tui` and `review` processes before restarting `watch` with
the new binary. The first command that opens a v12 database for writing
saves `diffmate.db.v12-backup` beside it before migrating to v13. Older
versions get a backup with their original version number. Runs from before v9
retain Grok as the reviewer with the CLI default model. The
`status` and `doctor` commands do not migrate the database.

A second bootstrap is not how a new binary is picked up. Copy the binary
again, then kickstart the job that is already loaded:

```text
cp target/release/diffmate ~/.local/bin/diffmate
launchctl kickstart -k gui/$UID/dev.diffmate.watch
```

## Remove

Run `diffmate service stop` and `diffmate service disable`. Remove the
plist from your dotfiles if you no longer want the LaunchAgent installed.

## Empty the logs

`StandardErrorPath` is `~/Library/Logs/diffmate/watch.log`.
`StandardOutPath` is `~/Library/Logs/diffmate/watch.out.log`. launchd
appends both streams. `diffmate` does not open a log. `watch` prints one
timestamped line per event to stderr, and launchd writes that stream to
`watch.log`.

Both files grow. There is no rotator in `diffmate` and no `newsyslog`
example. To empty them: bootout, then truncate or delete the two files,
then bootstrap. If the directory was removed, run
`mkdir -p -m 0700 ~/Library/Logs/diffmate` before bootstrap again. An
existing directory is not mode-changed by `mkdir -p`, which is why
`chmod 0700` stays on the page when the directory already exists.
