# TUI reference

dojo has two TUI views:

- The **home view** opens with `dojo` (no subcommand). It shows bookmarks and the log, and runs the bookmark workflows and common jj commands.
- The **workspace view** opens with `dojo ws tui`, or with `w` in the home view. It is the workspace switcher of the original `ji` tool.

Start both from any directory inside a [jj](https://jj-vcs.github.io) repository.

## Home view (`dojo`)

### Layout

- A header line: the repo name, the working-copy change (`@`), the current bookmark, and the push remote.
- The **log pane** (left): the `jj log` graph with jj's colours (or your `log-template`). `▶` marks the selected change. dojo starts here, on the working copy.
- The **bookmarks pane** (right): one row per bookmark. The columns are the local change, one column per remote (`@sundae`, `@origin`), and notes. A remote column shows ahead/behind against the local bookmark (`=`, `+2`, `-1`, `+2-1`), or the remote's change id when there is no local bookmark. A dim cell means that the local bookmark does not track that remote.
- A status line and a line of key hints. The hints name the remotes: `p push→sundae`, `y sync←origin`, `P PR` (or `P MR` on GitLab). `? keys` and `w workspaces` are always first.
- The header also shows the jj workspace that dojo runs in, for example `workspace default (w)`.

From 100 columns, the two panes are side by side. On a narrower terminal, dojo shows one pane at a time; `Tab` switches.

`Enter` opens the selected item. `Esc` (or `q`) goes back to the screen before.

### Bookmark view

`Enter` on a bookmark opens its view:

- At the top, the state of the bookmark: the local change, and one line per remote. Each line tells you if the remote is the same as your bookmark, has commits that you do not have (`y` sync), or does not have your commits (`p` push).
- **In `<bookmark>`**: the changes that the bookmark contains, from `trunk()` to the bookmark and the commits of its remote copies (for example new commits on `origin`). These are the changes that you get when you switch to the bookmark or fetch it. The same list as `jj log -r 'trunk()..<bookmark>'`. A bookmark without own changes (for example `main`) shows its recent history.
- **After `<bookmark>`, not in it**: shown only when your working copy is on top of the local bookmark. These are the changes from the bookmark up to your working copy (`jj log -r '<bookmark>..@'`). They are not in the bookmark, and a push of the bookmark does not send them. From 100 columns, this log is left of the "In" log. On a narrower terminal, it is above it.

`j`/`k` select a change, and `Enter` opens it. `Tab` moves between the two logs. `s`, `p`, `y`, and `P` act on this bookmark.

`b` in the "After" log sets the bookmark to the selected change (`jj bookmark set --revision <change> -- <bookmark>`). The selected change and the changes below it become part of the bookmark. dojo selects the newest change with content first, because the working copy is often an empty change. jj refuses to move a bookmark backwards or sideways. The bookmark moves only in your local repo: press `p` to push it.

### Change detail

`Enter` on a change opens its detail:

- The header: the description title, the change and commit ids, the author, the time, the state (working copy, empty, conflict, immutable), and the bookmarks. A long description is cut; `v` shows all of it.
- The **files**: one row per file, with the status (`A` added, `M` modified, `D` deleted, `R` renamed, `C` copied) and the added and removed line counts.
- The **diff** of the selected file: old and new line numbers, added lines in green, removed lines in red, and the changed part of a changed line in a stronger colour.

From 100 columns, the files are left of the diff. On a narrower terminal, the files are above the diff.

| Key | Action |
|---|---|
| `Tab` | Move between the files and the diff |
| `j` `k` | Files: select a file. Diff: scroll one line |
| `J` `K` | Next / previous file (from the files or the diff) |
| `]` `[` | Next / previous hunk |
| `Space`, `PgDn`, `PgUp` | Page down / up in the diff |
| `g` `G` | Top / bottom of the diff |
| `←` `→` | Diff: scroll long lines to the left / right |
| `v` | Show the whole description, or less |
| `Esc` | Back |

The change keys (`d`, `n`, `e`, `S`, `a`, `x`, `u`) also work here.

### Key menu

`?` opens the key menu, like the keybindings menu of lazygit. It lists every key of the current screen in three groups:

- **Remote**: talks to the remotes and the forge (`f`, `p`, `y`, `P`).
- **Local**: changes the local repo or your files, not the remotes (`s`, `n`, `e`, `d`, `S`, `x`, `a`, `u`).
- **View**: changes nothing (`Enter`, `Tab`, `w`, `o`, `r`, `q`, and on the change detail `J`, `K`, `]`, `[`, `v`).

Below the list, the menu shows what the selected key changes. `j`/`k` select a key, `Enter` runs it, and `Esc` closes the menu. You can also press the key of an entry.

### What each action changes

The key menu and the preview use the same texts (from `src/tui/home/keymap.rs`):

| Key | Your files | Local repo | Remotes and forge |
|---|---|---|---|
| `f` fetch | No change. | Downloads new commits and updates the remote bookmarks (for example `main@origin`). jj moves a tracked local bookmark forward when it has no commits of its own. | No change. dojo only downloads. |
| `p` push | No change. | Can give an undescribed change a description, create or move the bookmark onto your work, and start a new empty change on top. | Uploads the bookmark to the push remote. In a Sundae session, Sundae forwards it to `origin` in the same push, and the forge can start CI. |
| `y` sync | Can change. When your working copy is on the bookmark, jj moves it on top of the new commits, and your files show them. Conflicts are possible. Your edits are not lost. | Fetches, then rebases your commits on the bookmark on top of the commits that others pushed to it on `origin`. | No change. Sync does not push. After the sync, the result box offers the push, and `Enter` runs it. |
| `P` pull request | No change. | Can push first, as `p` does. | Pushes the bookmark when the push remote does not have it yet. Then `gh pr create` (GitHub) or `glab mr create` (GitLab) creates a pull request or merge request from the bookmark into the default branch. dojo does not open a browser: the result box shows the link that `gh` or `glab` prints. |
| `s` switch | Change to the content of the bookmark. | Starts a new empty change on top of the bookmark (`jj new`). The edits in your old change stay in that change. | No change. dojo fetches first when it does not know the bookmark. |
| `n` new | Change to the content of the selected change. | Starts a new empty change on top of it and makes it your working copy. | No change. |
| `e` edit | Change to the content of the selected change. | Makes the selected change your working copy. | No change. |
| `d` describe | No change. | Changes the description (your editor). | No change. |
| `S` squash | No change. | Moves the edits of the change into its parent and removes the change. | No change. |
| `x` split | No change. | Splits the change in two (the diff editor). | No change. |
| `a` abandon | Can change, when the change is below your working copy. | Removes the change. Its children move to its parent. | No change. |
| `u` undo | Can change back. | Reverts the last jj operation (any jj command, not only dojo). | No change. A push or a pull request stays on the remote. |

### Command preview

Every key that changes something first opens a preview box. The box starts with **What changes**: the effect on your files, on the local repo, and on the remotes, as in the table above. Then it lists the exact commands (`$ jj ...`) and why dojo runs each one. For the bookmark workflows the preview is a dry run of the same code that `dojo push`, `dojo sync`, and the other commands use. Press `Enter` to run, or `Esc` to cancel. `j`/`k` scroll a box that is taller than the terminal. If the action cannot run now (for example a push of a bookmark that exists only on the remote), the box says why.

After the run, a result box shows each command, jj's output, and dojo's message. If dojo has a follow-up (for example `dojo sync` after a "forge has commits you lack" refusal, then the push after the sync), the result box shows it with its commands. Press `Enter` to run it.

Commands that need the terminal (`jj describe`, `jj squash` when jj asks for a description, `jj split`) run outside the TUI. dojo gives the terminal to jj and comes back when jj ends.

### Keys

| Key | Action |
|---|---|
| `Tab`, `←`, `→` | Switch between the log pane and the bookmarks pane (`h` log, `l` bookmarks) |
| `Tab` (bookmark view) | Switch between the "After" log and the "In" log |
| `j` `k` `↑` `↓` | Move the selection (`g` / `G`: first / last) |
| `Enter` | Log: open the change detail. Bookmarks: open the bookmark view |
| `Esc`, `q` | Go back. On the first screen, `q` quits |
| `f` | Fetch from all remotes (`dojo fetch`) |
| `s` | Switch to the selected bookmark (`dojo switch`) |
| `p` | Push the selected bookmark; in the log pane, push the current work (`dojo push`) |
| `y` | Sync the selected bookmark with the forge (`dojo sync`) |
| `P` | Open a pull request for the selected bookmark (`dojo pr`) |
| `d` | Describe the change (`jj describe <id>`, opens your editor) |
| `n` | New change on top of the change (`jj new <id>`) |
| `e` | Edit the change (`jj edit <id>`) |
| `S` | Squash the change into its parent (`jj squash --revision <id>`) |
| `a` | Abandon the change (`jj abandon <id>`) |
| `x` | Split the change (`jj split --revision <id>`, opens the diff editor) |
| `b` | Bookmark view, "After" log: set the bookmark to the selected change (`jj bookmark set --revision <id> -- <bookmark>`) |
| `u` | Undo the last jj operation (`jj undo`) |
| `o` | Operation log (`Esc` goes back) |
| `w` | Open the workspace view. `q` there comes back to the home view |
| `r` | Refresh (dojo also refreshes when another jj command changes the repo) |
| `?` | Key menu: every key, what it changes, and `Enter` to run it |
| `Ctrl+c` | Quit |

The change keys (`d`, `n`, `e`, `S`, `a`, `x`) act on the selected change in a log, on the shown change in the change detail, or on the local change of the selected bookmark. The bookmark keys (`s`, `p`, `y`, `P`) act on the selected bookmark in the bookmarks pane, on the bookmark of the bookmark view, or else on the current bookmark (see `dojo status`).

## Workspace view (`dojo ws tui`)

The workspace view is an interactive workspace browser: pick a workspace, inspect its revisions, and perform workspace-level operations without dropping to the shell. Everything it does is also available via `dojo ws <subcommand>` — see [cli.md](cli.md).

### Terms used on this page

- **Default workspace** — the workspace at the repository root (`default@`). It serves the role of the `main`/`master` branch in git. dojo protects it from being closed or transferred from.
- **Stale workspace** — a workspace whose on-disk working copy no longer matches jj's recorded state, usually because another process (another shell, an editor, an agent) modified the repo underneath it.
- **Orphaned workspace** — a workspace whose directory has been deleted on disk but whose entry remains in jj's workspace list.
- **Singular bookmark** — the bookmark whose name matches the workspace's `{{ bookmark }}` template value. dojo creates it on workspace creation and manages it automatically on close/transfer.

### Layout

Two panes, side by side:

- **Left pane** — the workspace list, with a sort indicator, an info panel, and the current workspace's path at the bottom. The info panel shows the selected workspace's description by default; press `i` to toggle to the changed-files view.
- **Right pane** — the commit graph (from `jj log`, with dojo's default or a custom `log-template`). Press `?` or `/` to replace the graph with the help pane.

Focus is on either the workspace list or the graph pane. Press `Tab` to toggle; `Esc` returns focus from the graph to the list.

### Workspace list columns

```
@ default              abcd1234   main, (feature)   initial import
+ feature-login        efgh5678   login              wip: login UI
+ scratch              ijkl9012                      (no description)
```

- **Gutter** — `@` = current workspace, `+` = other
- **Name** — the jj workspace name
- **Change ID** — 8-character prefix of the workspace's working-copy commit change ID
- **Bookmarks** — bookmarks at the workspace head, followed by bookmarks *behind* the head in parentheses
- **Description** — first line of the working-copy commit description (or `(no description)`)

#### Colors

| Color | Meaning |
|---|---|
| Green | The current workspace |
| Red   | Stale — another process modified the repo since the workspace's last snapshot |
| Blue  | Orphaned — the workspace directory no longer exists on disk |

#### Sort modes

Press `r` to cycle between:

1. **Log order** (default) — graph position
2. **Alphabetical** — by name
3. **Last modified** — most recent activity first

The sort indicator in the left pane header shows the active mode.

### Global keybindings

These apply in the default view (not inside a dialog). The same list is available in the TUI by pressing `?` or `/`.

#### Navigation

| Key | Action |
|---|---|
| `↑` / `k` | Move up (workspace list or graph, depending on focus) |
| `↓` / `j` | Move down |
| `→` | When on a workspace, step through its revision chain |
| `←` | Step back through the revision chain; returns to workspace level |
| `Enter` | Switch to the selected workspace (writes `cd` to the shell wrapper) |
| `Tab` | Toggle focus between workspace list and graph pane |
| `Esc` | Return focus from graph to workspace list |

#### Workspace operations (list focused)

| Key | Opens | Description |
|---|---|---|
| `n` | Create dialog | Create a new workspace |
| `x` | Close dialog  | Close the selected workspace |
| `s` | Sync dialog   | Sync the selected workspace with another |
| `t` | Transfer dialog | Transfer changes between workspaces without closing |
| `v` | Revision picker | Pick a revision to split (queues a split action) |
| `b` | Bookmarks dialog | Manage bookmarks on the selected workspace |
| `c` | Copy dialog   | Copy workspace metadata (path, name, change ID, etc.) to clipboard |
| `i` | (toggle)      | Toggle description vs. changed-files view in the info panel |
| `r` | (toggle)      | Cycle sort mode |
| `u` | (action)      | Update a stale workspace (opens the update-stale dialog) |
| `o` | Op log pane   | Swap the left pane for the jj operation log |

The default workspace (`default@`) cannot be closed (`x`) or transferred from (`t`).

Orphaned workspaces (blue) are simply forgotten by `x` — no dialog.

#### Undo / redo

| Key | Action |
|---|---|
| `Z` | Undo the last dojo action by running `jj op restore` to the pre-action op |
| `Y` | Redo the most recently undone action |

dojo records its own actions in a persisted history (`.dojo/action-history.json`) so that `Z`/`Y` only traverse dojo-initiated operations, not every jj operation in the repo.

#### Status line

| Key | Action |
|---|---|
| `p` | Copy the current status message to the clipboard |
| `P` | Clear the status message |

#### Graph pane (when focused)

| Key | Action |
|---|---|
| `k` / `↑` | Scroll up one line |
| `j` / `↓` | Scroll down one line |
| `u` | Scroll up half a page |
| `d` | Scroll down half a page |

#### General

| Key | Action |
|---|---|
| `?` or `/` | Toggle the help pane (replaces the graph pane) |
| `q` | Quit |

### Dialogs

#### Create

Opens on `n`. Four fields: bookmark name, revision to branch from, workspace path, description.

| Key | Action |
|---|---|
| `Tab` / `↓` | Next field |
| `Shift+Tab` / `↑` | Previous field |
| `→` / `←` | In the revision field, cycle candidate revisions from the selected workspace's chain |
| `Enter` | Confirm — creates the workspace, writes file templates, runs hooks |
| `Esc` | Cancel |

Line-editing keys (inside any text field): `Ctrl+a` (start), `Ctrl+e` (end), `Ctrl+u` (delete to start), `Ctrl+k` (delete to end), `Ctrl+w` (delete word backward), `Alt+b` / `Alt+f` (word backward/forward), `Backspace` / `Ctrl+h` (delete character).

#### Close and Transfer

Both open the same dialog. `x` opens it in close mode (the source workspace is forgotten after the operation); `t` opens it in transfer mode (both workspaces stay open). The dialog lists the operations available for the current sync state between source and target, along with a live preview of the jj command sequence that will run.

The command preview is dojo's honest statement of what the operation will do. If you are learning jj, reading (and `c`-copying) the preview is a reliable way to see how fast-forward / merge / rebase / squash map to sequences of `jj new`, `jj rebase`, and friends.

| Key | Action |
|---|---|
| `↑` / `↓` | Navigate the operation list |
| `←` / `→` | Cycle the target workspace |
| `a` | Jump to Adaptive |
| `1`–`4` | Jump to a keyed operation |
| `d` | (Close only) Jump to Detach |
| `b` | (Close only, when the workspace has bookmarks other than its singular bookmark) Cycle bookmark action: NoAction → Advance → Delete |
| `k` | (Close only) Toggle "delete files after close" |
| `c` | Copy the planned jj command sequence to the clipboard |
| `y` / `Enter` | Execute the highlighted operation |
| `Esc` | Cancel |

After a close with delete-files toggled on, a confirmation prompt appears: press `y` to proceed, any other key to cancel.

#### Sync

Opens on `s`. Shows the target selection and the derived operation.

| Key | Action |
|---|---|
| `←` / `k` | Cycle to the previous target |
| `→` / `j` | Cycle to the next target |
| `Enter` / `y` | Execute the sync |
| `Esc` | Cancel |

If the two workspaces are already in sync, no operation is offered — the dialog displays `in sync` and the confirm keys do nothing.

#### Bookmarks

Opens on `b`. Lists the bookmarks on the selected workspace with a per-bookmark action selector.

| Key | Action |
|---|---|
| `n` | Open the new-bookmark popup |
| `t` / `←` | Set action: Tug (move the bookmark to the workspace head) |
| `x` / `→` | Set action: Delete |
| `↑` / `k`, `↓` / `j` | Navigate bookmarks |
| `Space` | Toggle selection for the current bookmark |
| `a` | Select all |
| `Enter` / `y` | Apply the chosen actions to all selected bookmarks |
| `Esc` | Cancel |

The new-bookmark popup has two fields (name and change ID). `Tab` / `↑` / `↓` switch fields; `→` / `←` cycle candidate change IDs; line-editing keys work as in the Create dialog; `Enter` confirms; `Esc` cancels.

#### Copy

Opens on `c`. Lists workspace fields available for copying (name, path, change ID, short change ID, etc.).

| Key | Action |
|---|---|
| `↑` / `↓` | Navigate |
| `Enter` | Copy the selected value and close the dialog |
| `Esc` | Cancel |

#### Split (revision picker)

Opens on `v`. Lets you pick a revision from the selected workspace's chain to split interactively.

| Key | Action |
|---|---|
| `↑` / `k`, `↓` / `j` | Navigate |
| `Enter` | Confirm — dojo temporarily drops out of the alternate screen, runs `jj split` on the chosen revision interactively, then returns to the TUI |
| `Esc` | Cancel without splitting |

Because `jj split` prompts you to choose hunks, dojo hands the terminal back to jj for the duration of the split. Your TUI state returns when the split finishes.

#### Update stale

Triggered by `u` on a stale workspace. Lets you inspect the pending working-copy changes before resolving the staleness with `jj workspace update-stale`.

The diff is loaded on a background thread on demand — press `d` to start it. The diff is not loaded automatically because a stale workspace may have a large working copy, and dojo does not want to block the TUI.

| Key | Action |
|---|---|
| `d` | Start loading the diff (only if not already loaded or in progress) |
| `↑` / `k`, `↓` / `j` | Scroll the diff |
| `Enter` | Save the currently selected diff to `.dojo/diffs/<name>-<change_id>.patch` |
| `a` | Save all diffs to `.dojo/diffs/` |
| `y` | Resolve staleness (calls `jj workspace update-stale`) |
| `Esc` | Back to the list |

### Stale alert

A modal that blocks the TUI when dojo detects the *repo itself* is stale (op head moved under it).

| Key | Action |
|---|---|
| `r` | Save all stale diffs to `.dojo/diffs/`, then call `jj workspace update-stale` |
| `q` / `Esc` | Quit the TUI |

Actions `n`, `s`, `t`, `x`, `v`, `b` all open the stale alert instead of their normal dialog while the repo is stale.

### Operation log pane

Press `o` to swap the left pane for the jj operation log. The graph pane continues to show the repo graph at the selected operation.

| Key | Action |
|---|---|
| `↑` / `k`, `↓` / `j` | Navigate operations |
| `s` | Toggle snapshot-op visibility |
| `R` | Open the op-restore confirmation (restore to the selected operation) |
| `Z` / `Y` | Undo / redo dojo-initiated actions |
| `Tab` | Toggle focus to the graph |
| `o` / `Esc` (list focus) | Close the op log pane |

### Config warning modal

If `.config/dojo.toml` has template warnings (unknown variables, malformed delimiters), pressing `n` (create) opens the `ConfigWarning` modal first. From the modal you can proceed to the Create dialog or back out. See [configuration.md](configuration.md#template-validation).

### Summary of dialogs

| Dialog | Opened by | Confirm | Cancel |
|---|---|---|---|
| Create | `n` | `Enter` | `Esc` |
| Close | `x` | `y` / `Enter` | `Esc` |
| Transfer | `t` | `y` / `Enter` | `Esc` |
| Sync | `s` | `y` / `Enter` | `Esc` |
| Bookmarks | `b` | `y` / `Enter` | `Esc` |
| Copy | `c` | `Enter` | `Esc` |
| Split (revision picker) | `v` | `Enter` | `Esc` |
| Update stale | `u` on stale workspace | `y` | `Esc` |
| Stale alert | auto, on stale repo | `r` to resolve | `q` / `Esc` quits the TUI |
| Config warning | `n` when the config has warnings | `Enter` to proceed | `Esc` |
| Op restore | `R` in the op log pane | `y` | `Esc` |
| Confirm remove files | after a close with delete-files | `y` | any other key |
