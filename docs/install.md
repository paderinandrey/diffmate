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
Press `p` for a read-only preview of the review body and inline comments.
It omits dropped and undecided findings and hides the internal tracking
markers. A limitation only appears in the review body if you included it.
Use the arrows, Page Up, Page Down, Home or End to scroll.

Esc returns to the draft. Once all decisions are made, `a` approves,
`r` requests changes and `c` comments. On a current draft these keys
start publication immediately. A stale draft still requires confirmation.

## Update

Close older `tui` and `review` processes before restarting `watch` with
the new binary. The first command that opens a v5 database for writing
saves `diffmate.db.v5-backup` beside it before migrating to v6. The
`status` and `doctor` commands do not migrate the database.

A second bootstrap is not how a new binary is picked up. Copy the binary
again, then kickstart the job that is already loaded:

```text
cp target/release/diffmate ~/.local/bin/diffmate
launchctl kickstart -k gui/$UID/dev.diffmate.watch
```

## Remove

```text
launchctl bootout gui/$UID/dev.diffmate.watch
```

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
