---
type: Spec
title: "ikarita v0 spec — freshness: the setup and the check of the hooks"
description: "Specifies the hook scripts and their installation, the merge setting, the check that the hooks of a repository call ikarita (D121) with its short line, the command ikarita hooks and the shared hook script (D188 to D190), the setup at the first map and in each other clone, the removal of the hooks by hand, and what the tool owns in docs/ikarita/."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-28T15:58:59+09:00" }
---

This file specifies how the hooks get into a repository with no step to
remember (D70), the exact text of each hook script, the check that the
hooks of a repository call the tool (D121), the command `ikarita hooks`
that adds the hooks to a shared folder of hooks (D188, D189), and the
setup.

[Freshness: the hooks](/spec/11a-freshness-hooks.md) specifies what the
hooks do. [Freshness: the CI job and the versions](/spec/11c-freshness-ci.md)
specifies the CI job file, the versions, the local files and the tests.
[The commands](/spec/10a-commands.md) owns the options, the JSON output
and the exit codes of each command, and
[The commands: JSON and messages](/spec/10d-commands-output.md) owns the
text of each message.

# Requirements

- Git 2.31 or later (`git rev-parse --path-format=absolute`). An older git
  gives the error `git-too-old` of `10d`; the hook prints its failure
  line.
- macOS and Linux (D108). The hook scripts are POSIX `sh`.

# The hook scripts

The tool installs four hooks: `pre-commit`, `pre-merge-commit`,
`post-commit` and `post-merge`. The script has two orders: the kept
hook first for `pre-commit` and `pre-merge-commit`, and ikarita first
for `post-commit` and `post-merge`. Else only `<event>` and `<path>`
change. `<path>` is the absolute path of the binary that wrote the
script, in single quotes, with each `'` written as `'\''`: the first
entry `<folder>/ikarita` of the `PATH` (an absolute folder) whose real
path is the real path of the running binary, else the path that the
system gives for the running binary, with no symbolic link resolved. So
a link of a package manager (for example `/opt/homebrew/bin/ikarita`)
stays a link, and an upgrade does not break it. It serves when a
program starts git with a `PATH` that does not have `ikarita` (for
example an editor). The exact text for `pre-commit`:

```sh
#!/bin/sh
# Written by ikarita (hook script 6). Do not edit: ikarita writes this file again.
running="$(pwd -P):pre-commit"
[ "$IKARITA_HOOK_RUNNING" = "$running" ] && exit 0
IKARITA_HOOK_RUNNING="$running"
export IKARITA_HOOK_RUNNING
here="${0%/*}"
[ "$here" = "$0" ] && here=.
kept="$here/before-ikarita/pre-commit"
if [ -f "$kept" ] && [ -x "$kept" ]; then
  "$kept" "$@" || exit $?
fi
(
set -f; cd -P .; top=$PWD; main=; case "${GIT_DIR:-}" in /*/.git/worktrees/*) main="${GIT_DIR%%/.git/worktrees/*}";; esac; folders=; IFS=:; for folder in $PATH; do case "$folder" in /*) if cd -P "$folder" 2>/dev/null; then until [ . -ef "$top" ] || [ . -ef "$main" ] || [ . -ef .. ]; do cd -P .. 2>/dev/null || break; done; if [ . -ef "$top" ] || [ . -ef "$main" ] || [ ! . -ef .. ]; then :; else folders="${folders:+$folders:}$folder"; fi; fi;; esac; done; unset IFS; cd -P "$top"; PATH="${folders:-/}"
if command -v ikarita >/dev/null 2>&1 && ikarita help hook >/dev/null 2>&1; then
  ikarita hook pre-commit "$@" </dev/null || true
elif [ -x '/home/dev/.cargo/bin/ikarita' ]; then
  '/home/dev/.cargo/bin/ikarita' hook pre-commit "$@" </dev/null || true
elif command -v ikarita >/dev/null 2>&1; then
  ikarita hook pre-commit "$@" </dev/null || true
else
  echo 'ikarita: the map was not updated: the command "ikarita" was not found in your PATH (a folder of this repository does not count). Install it, then run "ikarita map" and commit.' >&2
fi
)
exit 0
```

The exact text for `post-commit` (the same lines, with no line for an
older or a missing tool; the lines of `kept` come after the lines of
ikarita):

```sh
#!/bin/sh
# Written by ikarita (hook script 6). Do not edit: ikarita writes this file again.
running="$(pwd -P):post-commit"
[ "$IKARITA_HOOK_RUNNING" = "$running" ] && exit 0
IKARITA_HOOK_RUNNING="$running"
export IKARITA_HOOK_RUNNING
here="${0%/*}"
[ "$here" = "$0" ] && here=.
kept="$here/before-ikarita/post-commit"
(
set -f; cd -P .; top=$PWD; main=; case "${GIT_DIR:-}" in /*/.git/worktrees/*) main="${GIT_DIR%%/.git/worktrees/*}";; esac; folders=; IFS=:; for folder in $PATH; do case "$folder" in /*) if cd -P "$folder" 2>/dev/null; then until [ . -ef "$top" ] || [ . -ef "$main" ] || [ . -ef .. ]; do cd -P .. 2>/dev/null || break; done; if [ . -ef "$top" ] || [ . -ef "$main" ] || [ ! . -ef .. ]; then :; else folders="${folders:+$folders:}$folder"; fi; fi;; esac; done; unset IFS; cd -P "$top"; PATH="${folders:-/}"
if command -v ikarita >/dev/null 2>&1 && ikarita help hook >/dev/null 2>&1; then
  ikarita hook post-commit "$@" </dev/null || true
elif [ -x '/home/dev/.cargo/bin/ikarita' ]; then
  '/home/dev/.cargo/bin/ikarita' hook post-commit "$@" </dev/null || true
fi
)
if [ -f "$kept" ] && [ -x "$kept" ]; then
  "$kept" "$@" || exit $?
fi
exit 0
```

- A file is "the ikarita script" when its second line starts with
  `# Written by ikarita`.
- The script contains the text `ikarita hook <event>`, so the check of
  the hooks (below) finds it.
- The kept hook of the repository runs with the same arguments and
  standard input, from `<hooks>/before-ikarita/<event>`: its file name is
  still the name of its event, so a hook that dispatches on
  `basename "$0"` (a dispatcher linked as several hooks) still works.
  When it fails, the script stops with its exit code, so the hook of the
  repository still decides (D70).
- **The order.** In `pre-commit` and `pre-merge-commit` the kept hook runs
  first and ikarita last, so ikarita maps the files after a formatter
  changed and added them (tested). In `post-commit` and `post-merge`
  ikarita runs first and the kept hook after it: ikarita can replace the
  commit there (D120, `11a`), so the kept hook sees the commit that stays
  on the branch, and a note that it adds, or a push that it makes, is of
  that commit (tested). Git ignores the exit code of these two hooks, so
  the order does not change what git does.
- The ikarita part never fails (D73).
- **Only the folders of the `PATH` outside of the repository (D1082).** Git runs a
  hook at the top of the worktree, so a folder of the `PATH` that is empty or relative
  (for example `node_modules/.bin`) is a folder of the repository, and a file `ikarita`
  there would run at each commit. `npm run`, `npx`, `yarn run` and `pnpm exec` add the
  same folder with its absolute path. The first line of the ikarita part takes these
  folders out: each folder that is empty, relative or not there, the top of the
  worktree, and each folder below it. In a linked worktree, the main working folder and
  each folder below it go too: `npm run` adds the `node_modules/.bin` of each folder
  above, and a worktree can be in the main folder. `GIT_DIR` gives the main folder.
  - The line goes from each folder of the `PATH` up to `/`, and compares the folders
    and not their names (`-ef`). So a link on the way, `/tmp` for `/private/tmp`, or
    another case of the letters on macOS hides nothing (tested). When a step up fails (a
    folder with no permission), the folder is left out: nobody knows where it is (tested).
  - `set -f` keeps a name with `*`, `?` or `[` as it is (tested).
  - With no such folder the `PATH` is `/`, because an empty one is the current folder.
  - The line starts no program. With 40 folders it takes 2 to 6 ms (dash, bash and ksh
    on macOS). It is tested in dash, bash, ksh and zsh as `sh`.
  - The result of `command -v` is not enough: some shells make the path absolute, others
    do not.
  - The part is in `( … )`, so the kept hook has the `PATH`, the options and the folder
    of the person (tested). `<hooks>` comes from `$0` with no `dirname`, which is a
    program of the `PATH` too.
  - **A person whose `ikarita` is in the repository on purpose**, for example in
    `node_modules` or in `target/`: the hook scripts and the driver run it with
    `<path>`, the binary that wrote them, as each other binary that is not in the
    `PATH`. The line of a hook manager has no `<path>`: there `ikarita` must be in a
    folder outside of the repository, and the line `hook-no-tool` says it.
  - **The other programs.** `ikarita` itself also looks for `git`, `go` and the program
    of the browser only in these folders (`10a`): with `npm run map`, a file
    `node_modules/.bin/git` ran before (tested with npm).
- **An older tool on the `PATH`.** The script runs `ikarita hook` from
  the `PATH` only when the probe `ikarita help hook` exits 0. A tool
  with `hook` gives its help there (exit 0). An older tool with no
  `hook`, for example 0.1.0-alpha.1, gives a usage error (exit 2):
  `help hook` is not `hook --help`, which alpha.1 takes as the help of
  the tool (exit 0). The probe sends both streams to `/dev/null`, needs
  no repository and writes nothing; it takes about 4 ms (measured with
  0.1.0-alpha.2 on macOS; alpha.1 about 2 ms). When the probe fails, the
  script runs `<path>`, the binary that wrote it, so the map stays
  current, and the older tool prints nothing (tested with a fake older
  tool and with a real build of alpha.1; audit before the release).
  Standard error of the hook is not redirected, so the lines of a
  working hook reach the person as they come (tested). The exit code of
  the hook itself chooses nothing: `ikarita hook` always exits 0
  (`10a`), and a hook that ran is never run a second time. Each version
  of the tool with `hook` must keep `help hook` with exit 0 (`10a`).
- **With no tool that can run the hook.** With an older tool on the
  `PATH` and no file at `<path>`, the script of `pre-commit` or
  `pre-merge-commit` runs `ikarita hook` of the `PATH`, so its usage
  error tells the developer to update it. With no `ikarita` on the
  `PATH` and none at `<path>`, it prints `hook-no-tool`. In each case
  that is one line for each commit (tested).
- **One line of a missing tool for each commit.** Only `pre-commit` and
  `pre-merge-commit` print `hook-no-tool`. A commit runs `pre-commit` and
  `post-commit`, and a merge runs `pre-merge-commit` and `post-merge`, so
  the line comes one time for each commit, not two (tested; audit of M2,
  finding 19). A fast-forward, a cherry-pick, a revert and
  `git commit --no-verify` run no hook before the commit, so they print
  no line of a missing tool.
- `IKARITA_HOOK_RUNNING` stops a loop: a hook manager that saved the
  ikarita script under a different name and runs it from its own hook
  gets an immediate exit 0 there (tested). Its value is the folder of the
  hook (the top of the worktree, `11a` fact 8, with no symbolic link) and
  the event, and the script stops only when the value is the same. So a
  kept hook that commits in another repository, or a commit of another
  event, still runs the hook of ikarita there (tested).
- With no kept hook, the lines of `kept` do nothing. So there are two
  texts, one for each order.

# The driver command

The value of `merge.ikarita.driver` is one line for `sh`, which git runs
for a file of `docs/ikarita/` that both branches changed (11d):

```sh
set -f; cd -P .; top=$PWD; main=; case "${GIT_DIR:-}" in /*/.git/worktrees/*) main="${GIT_DIR%%/.git/worktrees/*}";; esac; folders=; IFS=:; for folder in $PATH; do case "$folder" in /*) if cd -P "$folder" 2>/dev/null; then until [ . -ef "$top" ] || [ . -ef "$main" ] || [ . -ef .. ]; do cd -P .. 2>/dev/null || break; done; if [ . -ef "$top" ] || [ . -ef "$main" ] || [ ! . -ef .. ]; then :; else folders="${folders:+$folders:}$folder"; fi; fi;; esac; done; unset IFS; cd -P "$top"; PATH="${folders:-/}"; if command -v ikarita >/dev/null 2>&1; then ikarita merge-driver %O %A %B %P 2>/dev/null; s=$?; [ $s -le 1 ] && exit $s; fi; if [ -x '<path>' ]; then '<path>' merge-driver %O %A %B %P 2>/dev/null; s=$?; [ $s -le 1 ] && exit $s; fi; git merge-file -L current -L base -L other %A %O %B
```

Its first commands leave only the folders of the `PATH` outside of the repository,
as in the hook scripts (D1082). Git writes `%%` of a driver as `%`, which is the same
for `sh` here. The next `map`, `check`, `open` or `share` writes a value of
an earlier version again, and also an earlier hook script.

`<path>` is the path of the binary, as in the hook scripts. A path that
is not UTF-8, or that holds `%` (git expands it) or a line end, is left
out (`''`): then only the `PATH` finds the tool. With no tool, the driver
is the normal text merge of git, so a merge never loses a change: a map
page can then conflict, and its repair is `ikarita map` (D122).

`merge-driver` exits 0 (merged) or 1 (a conflict), and nothing else
(`10a`, `11d`). So the driver command takes exit 0 or 1 of a tool as
the result, and goes to the next way for each other exit: the `PATH`,
then `<path>`, then `git merge-file`. An older tool with no
`merge-driver` (0.1.0-alpha.1: a usage error, exit 2, the file not
touched) thus gives the result of the binary that set the driver, or the
normal text merge, and never a conflict only because of the older tool.
A conflict of a working `merge-driver` is never merged again, so the
file has one set of markers (tested; audit of M3). `merge-driver`
prints nothing, so `2>/dev/null` hides only the usage error of an older
tool. The driver value of an earlier version (with `elif`) is a value
of the tool: it is written again with this text, and it is removed as
the others when the hooks no longer call the tool (step 4).

# When the tool touches the hooks

- A repository **uses ikarita** when `docs/ikarita/README.md` exists at
  the top of the worktree and has the key `x-ikarita-format`.
- Each command that runs inside a repository that uses ikarita does two
  steps before its own work, in this order: "Installing the hooks" and
  "The check of the hooks" (D70, D121). In v0 these commands are `map`,
  `check`, `open` and `share`. `map --dry-run` does only the check.
- `hook` does neither: a hook never changes the hooks.
- A command that runs with no repository (`skill`, `unshare`,
  `share --list`) does nothing with the hooks.
- When the environment variable `CI` or `GITHUB_ACTIONS` is `true`, no
  command does either step: the clone of a CI job is thrown away, and CI
  is the guard (D68, D121).
- `map` and `check` print the one short line `hooks-missing` at each run
  until the hooks call the tool (D121, D188); it is never a note that is
  printed only one time. `open` and `share` do the two steps, but print
  no line of the check (D188): the line helps where the map is written
  or checked. Only `ikarita hooks` prints the line to add for each event
  ("The command hooks", below).
- A failure of a step is a warning; the command goes on.

# Installing the hooks

One installation runs at a time in a clone (not with `--dry-run`).
Before step 1 the tool takes an exclusive lock (`flock`) on
`<git common dir>/ikarita-hooks.lock`, opened with no symbolic link
followed, and holds it to the end of step 4; each `F` is read under the
lock, so two commands at the same time never move the hook of the
repository twice. The system frees the lock when the process ends, so a
crash leaves no stale lock. The tool removes the file before it frees
the lock; a process that gets the lock on a file that is no longer at
the path opens the path again. When another process holds the lock for
5 seconds, the tool writes nothing and prints the warning
`hooks-not-installed` with the path of the lock file and the message
`another run of ikarita holds this lock` (tested by a test that holds
the lock).

1. When `git config --get core.hooksPath` gives a value, in any scope,
   write no hook (D121) and go to step 4. The check of the hooks (below)
   then warns until the hooks of the repository call the tool. Only the
   command `ikarita hooks`, which a person runs, writes into a folder of
   `core.hooksPath` outside the worktree (D189, "The command hooks").
2. `H` = `<git common dir>/hooks`, the one folder of all worktrees of the
   clone (tested), where `<git common dir>` is
   `git rev-parse --git-common-dir` made absolute against the top, with no
   symbolic link resolved. Make it when it does not exist. When `H` is a
   symbolic link or not a folder, or the real path of
   `git rev-parse --path-format=absolute --git-path hooks` is not the real
   path of `<git common dir>` plus `/hooks`, write nothing: the warning
   `hooks-not-installed` with `it is a symbolic link` or `it is not a
   folder`. So no script is written outside the git folder.
3. For each of the four events, `F` = `H/<event>`. A hook file is read
   as in "The hook managers" (no link followed, no wait, at most 1 MiB);
   a file over the limit is a hook of the repository:
   1. `F` is a regular file and the script of a known hook manager (the
      markers of "The hook managers"): write nothing for this event, as
      for `core.hooksPath`. The check of the hooks then warns
      `hooks-missing` with the configuration file of the manager. When
      the kept place `H/before-ikarita/<event>` holds the script of a
      known manager (an earlier version kept it), it moves to
      `H/before-ikarita/<event>.<n>`, the first free `n` from 1, which
      does not run, with the line `hook-kept-older`: a manager such as
      the pre-commit framework in its migration mode runs the old
      ikarita script, which would run the kept script of the manager
      from another folder, and that fails (audit of M2, finding 3).
   2. `F` does not exist: write the script.
   3. `F` is the ikarita script: write it again only when its bytes are
      different from the text that this tool writes, and are not the
      text that this tool writes for another `<path>` at which a file
      that the user can run exists. So two binaries (for example a build
      from source and an installed one) do not write the scripts again
      at each run.
   4. Else `F` is a hook of the repository: move it to the kept place
      `H/before-ikarita/<event>` (make the folder). A file keeps its mode;
      a symbolic link stays a link to the same target (a relative target
      gets `../`; a link to the hook of one of the four events, or to its
      old kept place, names the kept copy `<event>` in the same folder,
      because the script of ikarita now has that place). When the kept place holds a hook with other bytes (a
      hook manager wrote its hook again; two links compare by their text,
      also a broken link; a file over the limit is never the same), that older hook first moves to
      `H/before-ikarita/<event>.<n>`, the first free `n` from 1, which
      does not run, with the line `hook-kept-older`. Nothing is deleted.
      Then write the script.
   5. A hook at `H/<event>.before-ikarita` (the place of an earlier
      version) moves to the kept place by the same rule, and the script
      is written again.
   When a move or the write of the script fails, each move of that event
   is taken back (the hook of the repository is at `F` again), and the
   warning `hooks-not-installed` follows. When step 2 writes nothing, go
   to step 4.
   Each write goes to a temporary file in `H`, gets mode 755, and is
   renamed onto `F`. The tool never changes the `.sample` files.
4. The merge setting (11d), two keys of the local git setting:
   `merge.ikarita.name` =
   `ikarita: keep the map page of this branch, the hook makes the map again; merge each other file`
   and `merge.ikarita.driver` = the driver command of "The driver
   command" (below). After step 3, the tool runs the check of the hooks
   (below) with no line printed (with `--dry-run`, an event whose script
   step 3 would write, or that has the script, counts as calling the
   tool):
   - **each of the four events calls the tool** (the scripts of ikarita,
     or the lines of the person in the folder of `core.hooksPath` or in
     the configuration file of a hook manager of step 3.1): set each key
     whose local value is different, with
     `git config --local <key> <value>`. A driver value for another
     `<path>` at which a file that the user can run exists is not
     different (as the scripts, step 3.3); a value of an earlier version
     is.
   - **else** (also when no script could be written, or the lock or git
     failed before step 2): no key is set, and each key whose local value
     is a value that a version of ikarita set (the name above or
     `ikarita: keep this page; the hook makes the map again`; a driver of
     "The driver command" for any `<path>`, the same text with `elif`
     of an earlier version, or `true`) is removed with
     `git config --local --unset <key>`. A key with another value (a
     driver of the person) stays.

   The reason: the driver keeps the map page of the current branch, and
   only `pre-merge-commit` and `post-merge` make the map of the merge
   again (`11a`). Without them, the merge commit would have a mixed map
   that only CI finds; with no driver, git reports a conflict in the map,
   and its repair is `ikarita map` (D122). A hook manager or
   `core.hooksPath` does not change this: no hook manager owns the
   merge setting (audit of M2, findings 4 and 20).
   A build from source (`11c`, "The builds") follows the same rule: the
   difference of a release build is only in the CI job file and the
   version of the map, never in the hooks or the merge setting. Its
   driver command names its own `<path>`, as its hook scripts do.
5. Print one line to standard error for each thing that changed (the lines
   of "The setup"). When nothing changed, print nothing. The line
   `hooks-installed` comes when at least one script was written, also an
   older script of the tool that is written again.
6. When a write fails, print the warning `hooks-not-installed`:
   `ikarita: the git hooks were not installed: <path>: <system message>.`
   and continue the command. `<path>` is the file (from the root when it
   is inside the worktree); for a git call that fails, it is the git
   command (`git config`, `git rev-parse`) and the message is its error.

The reasons for step 3.1: a hook manager writes its script again at
each of its installs (a new clone, an update, a `prepare` script). When
the tool moves that script aside, the manager moves the ikarita script
aside in its turn: the pre-commit framework to `<event>.legacy`, which
its migration mode runs, and lefthook to `<event>.old`, which never
runs. The cycle repeats at each install, and with the pre-commit
framework each commit fails, which breaks D73. So the configuration file
of the manager gets the line, as with `core.hooksPath`.

The reasons for step 1 (D121): a folder that `core.hooksPath` names
belongs to a hook manager or to the repository. When it is inside the
worktree, git reads it relative to each worktree, so each worktree has its
own copy (tested); when git tracks it, a hook that ikarita writes or
renames is a change of the repository that nobody reviewed. A hook manager
such as husky finds the job of its hook by the name of the file, so a
renamed hook silently does nothing (tested). A folder in the global
setting is shared by other repositories. So a person adds the line, in a
normal commit that a person reviews (D121), or, for a folder outside the
worktree, runs `ikarita hooks` (D189).

# The check of the hooks

The hook must be used, because it is the normal path that keeps the map
current (D121). So each command of "When the tool touches the hooks"
checks, after the installation, that the hooks of the repository call
`ikarita hook` (D121):

1. `H` = `git rev-parse --path-format=absolute --git-path hooks` (this
   follows `core.hooksPath`).
2. For each event, in the order `pre-commit`, `pre-merge-commit`,
   `post-commit`, `post-merge`: `F` = `H/<event>`. The event is
   **installed** when `F` is a regular file (after symbolic links), the
   user can run it (its mode has an execute bit), and `F` or a
   configuration file of the hook manager that `F` belongs to (see "The
   hook managers") **calls the tool**:
   - `F` is the ikarita script and holds the text `ikarita hook <event>`;
     or
   - one line of the file, which is not a comment (its first character
     that is not a space or a tab is not `#`), holds both the text
     `command -v ikarita` and the text `ikarita hook <event>`.
   So the line with no guard (`ikarita hook <event> "$@" || true`,
   which an earlier version asked for) does not count: with a `PATH`
   that has no `ikarita` it fails with no line of ikarita, and the check
   agrees with the text of the warning (audit of M2, finding 16).
   A line of an earlier version, which also searches the folders of the repository,
   still counts, so the map stays current: `map` and `check` print nothing.
   `ikarita hooks` prints the warning `hook-line-old` for it, with the new line,
   and still exits 0 (D1082). The tool never changes a file of the person here.
   When git cannot give `H`, each event is not installed, and the
   warning names `.git/hooks/<event>`.
3. The search is a search of the lines, with no parse. Each file is read
   as in "The hook managers"; a file that cannot be read (also a FIFO, a
   device or a file over the limit) counts as a file that does not call
   the tool.
4. When an event is not installed, the command reports it (D121, D188):
   - `map` and `check` print ONE line to standard error, at each run,
     for all the events, the warning `hooks-missing`. An event is
     **writable** when `ikarita hooks` can write its hook: there is no
     `core.hooksPath`, or its folder is outside the worktree and is not
     the folder of husky, and `F` is not the script of a known hook
     manager. When the first event that is not installed is writable,
     the line names the folder `H` (from the root inside the worktree,
     `~/<path>` inside the home folder (`HOME`), else absolute):

     ```text
     ikarita: the map does not update at each commit: the git hooks in <folder> do not run ikarita. Run "ikarita hooks" to add them.
     ```

     Else:

     ```text
     ikarita: the map does not update at each commit: the git hooks of this repository do not run ikarita. Run "ikarita hooks" to see the lines to add.
     ```

   - `ikarita hooks` prints the warning `hook-line-needed` for each event
     that is not installed after its writes. For a hook file, husky and
     lefthook it gives the line; for the pre-commit framework it gives an
     item of `repos:`:

     ```text
     ikarita: the git hook <event> does not run ikarita, so the map does not stay current. Add this line to <file>: <line>
     ikarita: the git hook <event> does not run ikarita, so the map does not stay current. Add this item to "repos:" in .pre-commit-config.yaml: <item>
     ```

   - `open` and `share` print nothing.

`<line>` for `pre-commit` and `pre-merge-commit`:

```text
(set -f; cd -P .; top=$PWD; main=; case "${GIT_DIR:-}" in /*/.git/worktrees/*) main="${GIT_DIR%%/.git/worktrees/*}";; esac; folders=; IFS=:; for folder in $PATH; do case "$folder" in /*) if cd -P "$folder" 2>/dev/null; then until [ . -ef "$top" ] || [ . -ef "$main" ] || [ . -ef .. ]; do cd -P .. 2>/dev/null || break; done; if [ . -ef "$top" ] || [ . -ef "$main" ] || [ ! . -ef .. ]; then :; else folders="${folders:+$folders:}$folder"; fi; fi;; esac; done; unset IFS; cd -P "$top"; PATH="${folders:-/}"; if command -v ikarita >/dev/null 2>&1; then ikarita hook <event> "$@" </dev/null || true; else echo "ikarita: the map was not updated: the command \"ikarita\" was not found in your PATH (a folder of this repository does not count). Install it, then run \"ikarita map\" and commit." >&2; fi)
```

`<line>` for `post-commit` and `post-merge`:

```text
(set -f; cd -P .; top=$PWD; main=; case "${GIT_DIR:-}" in /*/.git/worktrees/*) main="${GIT_DIR%%/.git/worktrees/*}";; esac; folders=; IFS=:; for folder in $PATH; do case "$folder" in /*) if cd -P "$folder" 2>/dev/null; then until [ . -ef "$top" ] || [ . -ef "$main" ] || [ . -ef .. ]; do cd -P .. 2>/dev/null || break; done; if [ . -ef "$top" ] || [ . -ef "$main" ] || [ ! . -ef .. ]; then :; else folders="${folders:+$folders:}$folder"; fi; fi;; esac; done; unset IFS; cd -P "$top"; PATH="${folders:-/}"; if command -v ikarita >/dev/null 2>&1; then ikarita hook <event> "$@" </dev/null || true; fi)
```

The line runs the tool as the ikarita script does: when it is in a folder of the
`PATH` outside of the repository (D1082), with the arguments of git and no standard input
(`</dev/null`), and else, only before a commit or a merge, it prints the
line `hook-no-tool` of `10d`, so a commit or a merge prints it one time
(hook script 4, audit of M2, finding 19); it never fails (D73). It holds
no `'`, so it fits in a single-quoted YAML scalar unchanged. In a YAML
file of lefthook it goes in a block scalar of `run:` (`run: |`, the line
on the next line), because it holds `: `. lefthook (2.3.3) and husky
(9.1.7) run it with `sh`, so it runs there as it is (tested with the real
programs).

`<item>` is one line of YAML in flow style, for the event:

```text
- {repo: local, hooks: [{id: ikarita-<event>, name: ikarita <event>, entry: sh -c, args: ['<line>'], language: system, pass_filenames: false, always_run: true, verbose: true, stages: [<event>]}]}
```

The pre-commit framework splits `entry` into words and runs them with no
shell, so the line itself cannot be the `entry`: with
`entry: |` and the line, each commit failed with
`Executable 'if' not found`, and git made no commit, which broke D73
(the verification of the audit of M2). So `entry` is `sh -c`, and the
line is its one argument in `args`, which the framework passes as it is.
`pass_filenames: false` gives the line no file names; `always_run: true`
runs it also with no staged file (the framework needs it for
`post-commit`); `verbose: true` shows the lines of ikarita (a replaced
commit, a warning) also when the hook passes, because the framework
hides the output of a hook that passes; `stages` is the event, with the
names of the stages of pre-commit 3.2 and later, which are the names of
the git hooks. The framework runs the item only for a hook that it
installed: `pre-commit install` installs only `pre-commit`, so the other
events need `pre-commit install --hook-type <event>`, or the top-level
key `default_install_hook_types: [pre-commit, pre-merge-commit,
post-commit, post-merge]` and `pre-commit install`. The warning comes
only for an event whose hook is already the script of the framework, so
it never needs that step; an event whose hook the framework did not
install keeps the ikarita script. The item goes in the list `repos:`, at
the indentation of the other items. The check takes only a line that is
exactly the item of the event, with only spaces or tabs before and after
it; any other text, also an older item of ikarita, is not installed, and
the warning gives the item again. The older item (`entry: |` with the
line, which an earlier version asked for) stops each commit, so it must
be replaced. A known limit: before a hook of `post-commit` and
`post-merge`, the framework stashes the changes that are not staged and
gives them back after it. So after `git commit <paths>` with the
`post-commit` hook of the framework, the repair of the index (`11a`, "The git
facts that the design uses", 2) finds a working folder that differs from `HEAD` and
changes nothing: the commit has the new map, the index keeps the old map
until the next commit, which maps the index again (tested by hand with
pre-commit 4.7.0). The ikarita script of `post-commit` has no such limit.

`<file>` is the configuration file of the manager of `F`, from the root;
with no manager, `F`, from the root when it is inside the worktree, else
absolute. With no `core.hooksPath`, the installation wrote the scripts, so
the check finds each event and prints nothing, except for an event whose
hook is the script of a known manager (step 3.1 of the installation). `map --json` and
`check --json` report the result in `hooks` and `hooksMissing` (`10d`).

## The hook managers

The tool knows the script of a hook manager only by an exact marker, so
that a hook that only names a manager is a hook of the repository. The
lines of a file are split at LF, with a CR at the end of a line removed.

| Hook manager | It is the manager of `F` when | Configuration files (from the root) | The warning names |
| --- | --- | --- | --- |
| husky 5 and later | the value of `core.hooksPath` ends with `.husky/_` or `.husky` | `.husky/<event>` | `.husky/<event>` |
| the pre-commit framework | `F` has the line `# File generated by pre-commit: https://pre-commit.com` | `.pre-commit-config.yaml` | `.pre-commit-config.yaml` |
| lefthook | `F` has a line that starts with `call_lefthook()` | `<base>.<ext>` for each `<base>` of `lefthook`, `.lefthook`, `.config/lefthook`, then of `lefthook-local`, `.lefthook-local`, `.config/lefthook-local`, and each `<ext>` of `yml`, `yaml`, `json`, `jsonc`, `toml`, in this order | the first file that exists and is not a local file, else `lefthook.yml` |
| husky 4 | the second line of `F` is `# husky` | `package.json`, `.huskyrc`, `.huskyrc.json`, `.huskyrc.yaml`, `.huskyrc.yml`, `.huskyrc.js`, `.huskyrc.cjs`, `husky.config.js`, `husky.config.cjs` | the first file that exists, else `package.json` |

The rows are tried in this order; the first row that matches gives the
manager. The check reads each configuration file that exists. The
installation (step 3.1) uses the rows of the markers of `F`: husky 5 and
later always use `core.hooksPath`.

A hook file or a configuration file is read with the shared bounded
read of `ikarita-exec`: the check first resolves the symbolic links of
the path (by the path, without an open), and the read then opens the
result with no symbolic link followed and with no wait, reads only a
regular file, and stops after 1 MiB. A FIFO, a socket, a device and a
larger file are not read (audit of M2, finding 14). The installation
reads the files of `H` with no symbolic link resolved.

The skill tells an agent to add the line or the item of
`hook-line-needed` in a normal commit that a person reviews
([The skill](/spec/15-skill.md), D121), and to run `ikarita hooks` only
when the person agrees (D189). The tool never changes a configuration
file of a hook manager.

# The command hooks

`ikarita hooks` makes the hooks that git uses in this repository call the
tool (D188, D189). A person runs it; no other command and no hook runs
it. It needs a repository, and runs also in a repository that does not
use ikarita yet and in CI, because a person asked for it. Its help is in
[The commands: open, skill, share, hook](/spec/10c-commands-open-skill.md).
Its steps:

1. `H` = `git rev-parse --path-format=absolute --git-path hooks` (it
   follows `core.hooksPath` of any scope, with `~` expanded by git).
   When a git call fails: the error `git-failed`, exit 2.
2. The kind of `H`:
   - **the folder of the clone**: `core.hooksPath` has no value;
   - **a repository folder**: the value ends with `.husky/_` or
     `.husky`, or the folder is inside the worktree or the main worktree of
     the clone: as `core.hooksPath` names it (`~`, `..`, a path from the top
     of the worktree and another case of the letters count), or after its
     symbolic links. One of the two is enough: a clone can bring a link at a
     folder of the repository, and the tool never writes through it (D1094);
   - **a shared folder**: each other value, for example `~/.githooks`.
3. For a shared folder only: under the lock of "Installing the hooks",
   make `H` when it does not exist (with its parent folders), then do
   step 3 of "Installing the hooks" in `H`, with the shared hook script
   (below) in place of the script of the clone: a hook of the person
   moves to `H/before-ikarita/<event>` and still runs; the script of a
   known hook manager gets no write; nothing is deleted; each write is
   a temporary file in `H`, mode 755, renamed onto `F`. A symbolic link
   `H` outside of the repository is followed: the person made it, and the
   files go into its target. A failure is the
   warning `hooks-not-installed`, with `<path>` absolute.
4. "Installing the hooks", as for `map` (with the lock): in the folder
   of the clone it writes the scripts; with `core.hooksPath` it writes
   nothing, and sets or removes the merge setting (step 4).
5. "The check of the hooks", with the warning `hook-line-needed` for each
   event that is not installed. So a repository folder and a hook
   manager get the line to add, and no write (D121).
6. The result on standard output, with `<folder>` as in the short line
   (`~/<path>` in the home folder):
   `The git hooks in <folder> run ikarita. The map updates at each commit.`
   when each event is installed, exit 0; else
   `The git hooks in <folder> do not all run ikarita. Add the lines above, then run "ikarita hooks" again.`,
   exit 1. With `--json`, the result `hooks` of
   [The commands: JSON and messages](/spec/10d-commands-output.md).

The checks of `H` and of `before-ikarita/` come before the writes, and the
writes use paths. A small gap stays: a program that changes the folder of the
hooks at the same moment can move a write to another place. Such a program
already runs as the person.

A second run finds each script of the tool in place ("Installing the
hooks", step 3.3) and changes nothing: it prints only its result. The
next `map` and `check` in a repository that uses ikarita find the hooks,
print no line, and set the merge setting (step 4).

## The shared hook script

The script of a shared folder is the script of "The hook scripts", with
two changes: the second line says `shared hook script 2`, a third line
says why, and the part of the tool runs only when
`docs/ikarita/README.md` is a file at the top of the worktree (the
current folder of a hook, `11a` fact 8). The kept hook always runs. The
exact text for `pre-commit`:

```sh
#!/bin/sh
# Written by ikarita (shared hook script 2). Do not edit: ikarita writes this file again.
# In a repository with no docs/ikarita/README.md, only the kept hook runs.
running="$(pwd -P):pre-commit"
[ "$IKARITA_HOOK_RUNNING" = "$running" ] && exit 0
IKARITA_HOOK_RUNNING="$running"
export IKARITA_HOOK_RUNNING
here="${0%/*}"
[ "$here" = "$0" ] && here=.
kept="$here/before-ikarita/pre-commit"
if [ -f "$kept" ] && [ -x "$kept" ]; then
  "$kept" "$@" || exit $?
fi
if [ -f docs/ikarita/README.md ]; then
(
set -f; cd -P .; top=$PWD; main=; case "${GIT_DIR:-}" in /*/.git/worktrees/*) main="${GIT_DIR%%/.git/worktrees/*}";; esac; folders=; IFS=:; for folder in $PATH; do case "$folder" in /*) if cd -P "$folder" 2>/dev/null; then until [ . -ef "$top" ] || [ . -ef "$main" ] || [ . -ef .. ]; do cd -P .. 2>/dev/null || break; done; if [ . -ef "$top" ] || [ . -ef "$main" ] || [ ! . -ef .. ]; then :; else folders="${folders:+$folders:}$folder"; fi; fi;; esac; done; unset IFS; cd -P "$top"; PATH="${folders:-/}"
if command -v ikarita >/dev/null 2>&1 && ikarita help hook >/dev/null 2>&1; then
  ikarita hook pre-commit "$@" </dev/null || true
elif [ -x '/home/dev/.cargo/bin/ikarita' ]; then
  '/home/dev/.cargo/bin/ikarita' hook pre-commit "$@" </dev/null || true
elif command -v ikarita >/dev/null 2>&1; then
  ikarita hook pre-commit "$@" </dev/null || true
else
  echo 'ikarita: the map was not updated: the command "ikarita" was not found in your PATH (a folder of this repository does not count). Install it, then run "ikarita map" and commit.' >&2
fi
)
fi
exit 0
```

For `post-commit` and `post-merge`, the guarded part of the tool comes
before the lines of `kept`, as in the script of the clone.

The reason: a folder of `core.hooksPath` in the global setting runs in
each repository of the person. In a repository with no map, and in a
folder that is not a git repository, the script only runs the kept
hook: it starts no program of ikarita, writes no file and prints no
line, and it also prints no line of a missing tool (tested). The
command `ikarita hook` itself also does nothing there (`11a`, step 3),
so the guard only saves the start of a program at each commit. It is a
script of the tool (its second line), and it holds `ikarita hook
<event>` on a line with `command -v ikarita`, so the check of the hooks
counts it.

# The setup

## The first `map` in a repository

It is the first `map` when `docs/ikarita/README.md` does not exist in the
working folder (D70). `map` then:

1. writes the map folder (D71), with `.gitattributes` and `.gitignore`;
2. installs the hooks and the merge setting (above), and checks them;
3. writes the CI job file (`11c`), when no file with that path exists (a
   file with the same bytes is no action and no line; a write that fails
   is a warning with the code and the text of `write-failed`, and `map`
   goes on). A build from source writes no CI job file, and the first
   release build that adopts its map does this step then (`11c`, "The
   builds", D161);
4. prints to standard error the lines below, one line each, in this
   order, for each thing that it did. `map` itself prints its file lines,
   its summary and the line that names the files to commit
   ([The commands: map and check](/spec/10b-commands-map-check.md)).

```text
ikarita: installed the git hooks pre-commit, pre-merge-commit, post-commit and post-merge; they keep the map current at each commit and merge.
ikarita: kept the hook pre-commit that was there; it runs first, as before-ikarita/pre-commit.
ikarita: kept the older hook pre-commit as .git/hooks/before-ikarita/pre-commit.1; it does not run.
ikarita: set the merge driver "ikarita" in the git setting of this clone.
ikarita: wrote .github/workflows/ikarita.yml; CI checks the map at each push and pull request.
```

The line of a kept hook says `it runs first` for `pre-commit` and
`pre-merge-commit`, and `it runs after ikarita` for `post-commit` and
`post-merge` ("The order", above):
`ikarita: kept the hook post-merge that was there; it runs after ikarita, as before-ikarita/post-merge.`

Each line is one action of the setup, with a code for the JSON result
`setup` of `10d` (`path` from the root, or null):

| Line | `action` | `path` |
| --- | --- | --- |
| installed the git hooks | `hooks-installed` | null |
| kept the hook | `hook-kept` | null |
| kept the older hook | `hook-kept-older` | null |
| set the merge driver | `merge-driver-set` | null |
| removed the merge driver | `merge-driver-removed` | null |
| wrote the CI job file | `ci-job-written` | `.github/workflows/ikarita.yml` |
| did not write the CI job file | `ci-job-not-written` | `.github/workflows/ikarita.yml` |
| installed no git hook (in CI) | `hooks-skipped-ci` | null |
| installed the skill for agents (D327, `15`) | `skill-installed` | the absolute path of the `SKILL.md` |
| updated the skill for agents (each map, `15`) | `skill-updated` | the absolute path of the `SKILL.md` |

When `CI` or `GITHUB_ACTIONS` is `true`, the first `map` writes the map
folder and the CI job file, but does not do step 2: it installs no hook,
sets no merge setting and checks no hook. In place of lines 1 to 3 it
prints the one line
`ikarita: installed no git hook and no merge driver, because this runs in CI; run "ikarita map" in a clone on a computer to install them.`
with the `action` `hooks-skipped-ci` (`path` null).

The second line is there once for each kept hook. With `core.hooksPath`,
lines 1 to 3 are not printed, the line of the merge driver comes only
when the hooks of the person already call the tool, and the short line
of the check of the hooks follows. When step 4 removes the keys, the line is
`ikarita: removed the merge driver "ikarita" from the git setting of this clone, because the git hooks do not run ikarita.` When a different file has the path of the CI job file, the last
line is
`ikarita: did not write .github/workflows/ikarita.yml: a different file has this name.`
For a build from source, the last line is
`ikarita: did not write .github/workflows/ikarita.yml: this build of ikarita is not a release, and crates.io can lack its version. The first release build that runs here writes it.`
with the same `action` `ci-job-not-written`.

The setup never changes another file of the repository (D70): no
`.gitignore`, no other workflow, no global or system git setting, no hook
other than the four events, no configuration file of a hook manager, no
index entry, and no commit. With `--dry-run`, `map` prints none of these
lines and writes nothing; its JSON lists the actions with `done` false
(`10b`, `10d`).

## Each other clone

In each other clone, the first run of any command installs the hook (D70):
the rule of "When the tool touches the hooks". The first time, the tool
prints the lines of step 5, for example
`ikarita: installed the git hooks pre-commit, pre-merge-commit, post-commit and post-merge; they keep the map current at each commit and merge.`
After that each run finds nothing to change and prints nothing.

## Removing the hooks

The tool has no command that removes the hooks. A person removes them by
hand, in each clone, with `H` = `.git/hooks` (the folder of step 2 of
"Installing the hooks"):

1. Delete each of the four scripts that the tool wrote:
   `H/pre-commit`, `H/pre-merge-commit`, `H/post-commit` and
   `H/post-merge`, each only when its second line starts with
   `# Written by ikarita`.
2. For each event, move the kept hook `H/before-ikarita/<event>` back to
   `H/<event>`. An older hook at `H/before-ikarita/<event>.<n>` did not
   run; the person decides if it goes back. Then delete the empty folder
   `H/before-ikarita`.
3. Remove the merge setting: `git config --local --remove-section merge.ikarita`.
   The line `merge=ikarita` in `docs/ikarita/.gitattributes` can stay:
   with no driver in the git setting, git merges those files as text.

The next command of "When the tool touches the hooks" (`map`, `check`,
`open`, `share`) installs the hooks and the merge setting again, while
the repository uses ikarita. No setting of the tool stops this (D70,
D121). Only two cases install nothing: `CI` or `GITHUB_ACTIONS` is
`true` for the command, or `core.hooksPath` has a value (step 1); then
`map` and `check` print `hooks-missing` at each run.

The hooks that `ikarita hooks` wrote into a shared folder (D189) are
removed in the same way, with `H` = that folder: delete each of the four
files whose second line starts with `# Written by ikarita`, move each
`H/before-ikarita/<event>` back to `H/<event>`, and delete the empty
folder `H/before-ikarita` (D190). No command writes them again: only
`ikarita hooks` writes there. The merge setting of each clone goes at
the next command of that clone, because its hooks no longer call the
tool (step 4). To stop using
ikarita in a repository, remove the hooks and the folder `docs/ikarita/`
in a commit, and remove `.github/workflows/ikarita.yml`.

# What the tool owns in `docs/ikarita/`

The tool owns the folder (D71). Which files are files of ikarita, the
safety rule, and the four groups of `check` (`different`, `missing`,
`extra`, `foreign`) are in [The committed map](/spec/09a-committed-map.md).
When `map` or a hook finds a foreign file, it writes the map, keeps the
file, never adds it to the index, and prints the warning `foreign-file`.
When a page of the new map has the path of a foreign file, the map is not
written: `map` stops with `map-folder-blocked`, exit 2, and the hook prints
its failure line. `check` compares the folder of the working folder with
the map that the working folder gives, and writes nothing
([The commands: map and check](/spec/10b-commands-map-check.md)). After a
partial commit the working folder holds the map of the commit, so a local
`check` with uncommitted code changes can fail; in CI the checkout has
none.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D18, D70 | The hook scripts; When the tool touches the hooks; Installing the hooks; The setup |
| D68 | When the tool touches the hooks (CI) |
| D71 | The setup; What the tool owns |
| D72 | Installing the hooks (step 4); The driver command |
| D73 | The hook scripts |
| D108 | Requirements |
| D121 | When the tool touches the hooks; Installing the hooks (step 1); The check of the hooks |
| D188 | When the tool touches the hooks; The check of the hooks (step 4); The command hooks |
| D189 | Installing the hooks (step 1); The command hooks; The shared hook script |
| D1082 | The hook scripts; The driver command; The check of the hooks |
| D190 | Removing the hooks; The check of the hooks (the folder as `~/<path>`) |

# Related

- [Freshness: the hooks](/spec/11a-freshness-hooks.md)
- [Freshness: the CI job and the versions](/spec/11c-freshness-ci.md)
- [Freshness: merges](/spec/11d-freshness-merges.md)
- [The committed map](/spec/09a-committed-map.md)
- [The commands: the common rules](/spec/10a-commands.md)
- [The commands: map and check](/spec/10b-commands-map-check.md)
- [The commands: JSON and messages](/spec/10d-commands-output.md)
- [The skill](/spec/15-skill.md)
