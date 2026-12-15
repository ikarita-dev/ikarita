---
type: Spec
title: "ikarita v0 spec — freshness: the setup and the check of the hooks"
description: "Specifies the hook scripts and their installation, the merge setting, the check that the hooks of a repository call ikarita (D121) with its warning, the setup at the first map and in each other clone, and what the tool owns in docs/ikarita/."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-14T23:23:34+09:00" }
---

This file specifies how the hooks get into a repository with no step to
remember (D70), the exact text of each hook script, the check that the
hooks of a repository call the tool (D121), and the setup.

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
script, in single quotes, with each `'` written as `'\''`. It serves
when a program starts git with a `PATH` that does not have `ikarita`
(for example an editor). The exact text for `pre-commit`:

```sh
#!/bin/sh
# Written by ikarita (hook script 2). Do not edit: ikarita writes this file again.
running="$(pwd -P):pre-commit"
[ "$IKARITA_HOOK_RUNNING" = "$running" ] && exit 0
IKARITA_HOOK_RUNNING="$running"
export IKARITA_HOOK_RUNNING
kept="$(dirname "$0")/before-ikarita/pre-commit"
if [ -f "$kept" ] && [ -x "$kept" ]; then
  "$kept" "$@" || exit $?
fi
if command -v ikarita >/dev/null 2>&1; then
  ikarita hook pre-commit "$@" </dev/null || true
elif [ -x '/home/dev/.cargo/bin/ikarita' ]; then
  '/home/dev/.cargo/bin/ikarita' hook pre-commit "$@" </dev/null || true
else
  echo 'ikarita: the map was not updated: the command "ikarita" was not found. Install it, then run "ikarita map" and commit.' >&2
fi
exit 0
```

The exact text for `post-commit` (the same lines; the lines of `kept`
come after the lines of ikarita):

```sh
#!/bin/sh
# Written by ikarita (hook script 2). Do not edit: ikarita writes this file again.
running="$(pwd -P):post-commit"
[ "$IKARITA_HOOK_RUNNING" = "$running" ] && exit 0
IKARITA_HOOK_RUNNING="$running"
export IKARITA_HOOK_RUNNING
kept="$(dirname "$0")/before-ikarita/post-commit"
if command -v ikarita >/dev/null 2>&1; then
  ikarita hook post-commit "$@" </dev/null || true
elif [ -x '/home/dev/.cargo/bin/ikarita' ]; then
  '/home/dev/.cargo/bin/ikarita' hook post-commit "$@" </dev/null || true
else
  echo 'ikarita: the map was not updated: the command "ikarita" was not found. Install it, then run "ikarita map" and commit.' >&2
fi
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
- `IKARITA_HOOK_RUNNING` stops a loop: a hook manager that saved the
  ikarita script under a different name and runs it from its own hook
  gets an immediate exit 0 there (tested). Its value is the folder of the
  hook (the top of the worktree, `11a` fact 8, with no symbolic link) and
  the event, and the script stops only when the value is the same. So a
  kept hook that commits in another repository, or a commit of another
  event, still runs the hook of ikarita there (tested).
- With no kept hook, the lines of `kept` do nothing. So there are two
  texts, one for each order.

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
- The warning `hooks-missing` is printed at each run until the hooks call
  the tool (D121); it is never a note that is printed only one time.
- A failure of a step is a warning; the command goes on.

# Installing the hooks

1. When `git config --get core.hooksPath` gives a value, in any scope,
   write no hook and no merge setting (D121). Stop. The check of the hooks
   (below) then warns until the hooks of the repository call the tool.
2. `H` = `<git common dir>/hooks`, the one folder of all worktrees of the
   clone (tested), where `<git common dir>` is
   `git rev-parse --git-common-dir` made absolute against the top, with no
   symbolic link resolved. Make it when it does not exist. When `H` is a
   symbolic link or not a folder, or the real path of
   `git rev-parse --path-format=absolute --git-path hooks` is not the real
   path of `<git common dir>` plus `/hooks`, write nothing: the warning
   `hooks-not-installed` with `it is a symbolic link` or `it is not a
   folder`. So no script is written outside the git folder.
3. For each of the four events, `F` = `H/<event>`:
   1. `F` does not exist: write the script.
   2. `F` is the ikarita script: write it again only when its bytes are
      different from the text that this tool writes.
   3. Else `F` is a hook of the repository: move it to the kept place
      `H/before-ikarita/<event>` (make the folder). A file keeps its mode;
      a symbolic link stays a link to the same target (a relative target
      gets `../`; a link to the hook of one of the four events, or to its
      old kept place, names the kept copy `<event>` in the same folder,
      because the script of ikarita now has that place). When the kept place holds a hook with other bytes (a
      hook manager wrote its hook again; two links compare by their text,
      also a broken link), that older hook first moves to
      `H/before-ikarita/<event>.<n>`, the first free `n` from 1, which
      does not run, with the line `hook-kept-older`. Nothing is deleted.
      Then write the script.
   4. A hook at `H/<event>.before-ikarita` (the place of an earlier
      version) moves to the kept place by the same rule, and the script
      is written again.
   When a move or the write of the script fails, each move of that event
   is taken back (the hook of the repository is at `F` again), and the
   warning `hooks-not-installed` follows.
   Each write goes to a temporary file in `H`, gets mode 755, and is
   renamed onto `F`. The tool never changes the `.sample` files.
4. Set the merge setting when a value is different:
   `git config --local merge.ikarita.name "ikarita: keep this page; the hook makes the map again"`
   and `git config --local merge.ikarita.driver true`.
5. Print one line to standard error for each thing that changed (the lines
   of "The setup"). When nothing changed, print nothing. The line
   `hooks-installed` comes when at least one script was written, also an
   older script of the tool that is written again.
6. When a write fails, print the warning `hooks-not-installed`:
   `ikarita: the git hooks were not installed: <path>: <system message>.`
   and continue the command. `<path>` is the file (from the root when it
   is inside the worktree); for a git call that fails, it is the git
   command (`git config`, `git rev-parse`) and the message is its error.

The reasons for step 1 (D121): a folder that `core.hooksPath` names
belongs to a hook manager or to the repository. When it is inside the
worktree, git reads it relative to each worktree, so each worktree has its
own copy (tested); when git tracks it, a hook that ikarita writes or
renames is a change of the repository that nobody reviewed. A hook manager
such as husky finds the job of its hook by the name of the file, so a
renamed hook silently does nothing (tested). A folder in the global
setting is shared by other repositories. So a person adds the line, in a
normal commit that a person reviews (D121).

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
   user can run it (its mode has an execute bit), and the text
   `ikarita hook <event>` is in `F` or in the configuration file of the
   hook manager that `F` belongs to. When git cannot give `H`, each event
   is not installed, and the warning names `.git/hooks/<event>`:

| Hook manager | It is the manager of `F` when | Configuration file (from the root) |
| --- | --- | --- |
| husky | the value of `core.hooksPath` ends with `.husky/_` or `.husky` | `.husky/<event>` |
| lefthook | `F` contains the text `lefthook` | `lefthook.yml`, `lefthook.yaml`, `.lefthook.yml`, `.lefthook.yaml`: the search reads each that exists; the warning names the first that exists in this order, or `lefthook.yml` when none exists |
| the pre-commit framework | `F` contains the text `pre-commit.com` | `.pre-commit-config.yaml` |

3. The search is a plain search of the bytes, with no parse. A file that
   cannot be read counts as a file without the text.
4. For each event that is not installed, print the warning `hooks-missing`
   to standard error, at each run, until the hooks call the tool (D121):

```text
ikarita: the git hook <event> does not run ikarita, so the map does not stay current. Add the line 'ikarita hook <event> "$@" || true' to <file>.
```

`<file>` is the configuration file of the manager of `F`, from the root;
with no manager, `F`, from the root when it is inside the worktree, else
absolute. With no `core.hooksPath`, the installation wrote the scripts, so
the check finds each event and prints nothing. `map --json` and
`check --json` report the result in `hooks` and `hooksMissing` (`10d`).

The skill tells an agent to add these lines in a normal commit that a
person reviews ([The skill](/spec/15-skill.md), D121). The tool never
changes a configuration file of a hook manager.

# The setup

## The first `map` in a repository

It is the first `map` when `docs/ikarita/README.md` does not exist in the
working folder (D70). `map` then:

1. writes the map folder (D71), with `.gitattributes`;
2. installs the hooks and the merge setting (above), and checks them;
3. writes the CI job file (`11c`), when no file with that path exists (a
   file with the same bytes is no action and no line; a write that fails
   is a warning with the code and the text of `write-failed`, and `map`
   goes on);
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
| wrote the CI job file | `ci-job-written` | `.github/workflows/ikarita.yml` |
| did not write the CI job file | `ci-job-not-written` | `.github/workflows/ikarita.yml` |
| installed no git hook (in CI) | `hooks-skipped-ci` | null |

When `CI` or `GITHUB_ACTIONS` is `true`, the first `map` writes the map
folder and the CI job file, but does not do step 2: it installs no hook,
sets no merge setting and checks no hook. In place of lines 1 to 3 it
prints the one line
`ikarita: installed no git hook and no merge driver, because this runs in CI; run "ikarita map" in a clone on a computer to install them.`
with the `action` `hooks-skipped-ci` (`path` null).

The second line is there once for each kept hook. With `core.hooksPath`,
lines 1 to 3 are not printed, and the warnings of the check of the hooks
follow. When a different file has the path of the CI job file, the last
line is
`ikarita: did not write .github/workflows/ikarita.yml: a different file has this name.`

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
| D73 | The hook scripts |
| D108 | Requirements |
| D121 | When the tool touches the hooks; Installing the hooks (step 1); The check of the hooks |

# Related

- [Freshness: the hooks](/spec/11a-freshness-hooks.md)
- [Freshness: the CI job and the versions](/spec/11c-freshness-ci.md)
- [Freshness: merges](/spec/11d-freshness-merges.md)
- [The committed map](/spec/09a-committed-map.md)
- [The commands: the common rules](/spec/10a-commands.md)
- [The commands: map and check](/spec/10b-commands-map-check.md)
- [The commands: JSON and messages](/spec/10d-commands-output.md)
- [The skill](/spec/15-skill.md)
