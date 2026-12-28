---
type: Spec
title: "ikarita v0 spec — freshness: the hooks"
description: "Specifies the rule that keeps the committed map current, the command ikarita hook for each git event, the replacement of a commit (D120, specified in 11e), the paths that the hook adds, the failures of a hook, and which git events give a right map."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-28T15:58:59+09:00" }
---

This file specifies how the committed map stays the map of the code: the
git hooks, the command `ikarita hook <event>`, the git events that the
hooks cover and those that only the guard covers.
[Freshness: merges](/spec/11d-freshness-merges.md) specifies what happens
to the map folder at a merge, and the repair after a conflict (D72, D122).

[Freshness: the setup](/spec/11b-freshness-setup.md) specifies the hook
scripts, their installation, the check of the hooks (D121) and the setup.
[Freshness: the CI job and the versions](/spec/11c-freshness-ci.md)
specifies the CI job file, the versions, the local files and the tests.
The rules about git come from real runs with git 2.54.0 on macOS; the
tests of the repository of ikarita repeat them (`11c`).

# The rule

- The map in a commit is the map of the code in that commit (D66). The map
  is committed in the same branch as the code (D66).
- Two mechanisms keep the rule. The git hooks are the normal path: they
  make the map at each commit and each local merge, and put it in that
  same commit (D67). `ikarita check` in CI is the guard: it is red when the
  map of a pushed commit is old (D68). CI does not repair; the repair is
  `ikarita map` and one commit (D68).
- No update depends on agent memory (D10): a hook or a CI job runs the
  tool, never a skill or a person who remembers a rule.
- On `development` and `main`, when everything is committed, the map
  agrees with the code (D13): a commit that reaches them with an old map
  makes CI red.
- The hook never stops a commit (D73), and it never builds the code and
  never uses the network (D59).
- At each commit, the hook names the parts that the commit touches and
  that have no description (D341), so that the agent that
  commits sees it at once in the output of `git commit`. Each line names
  the part and the command `ikarita describe` (D519). It does not stop the
  commit: `ikarita check` in CI names the parts again, and it fails on
  them only with `required = true` (D594).
- At a local merge, and at one `git cherry-pick` or one `git revert`, the
  hook replaces the commit that git just made with the same commit plus
  the new map (D120). Git writes the tree of a merge commit before a hook
  can add the map, and a cherry-pick or a revert runs no `pre-commit`
  hook (D120).
- The hook must be used: it is the normal path that keeps the map current.
  When a repository sends git to its own folder of hooks, no command
  writes a hook there by itself, and `map` and `check` print one short
  line until the hooks call `ikarita hook` (D121, D188). The line names
  `ikarita hooks`: a person runs it to add the hooks to a shared folder
  of hooks outside the repository, such as `~/.githooks`, or to see the
  line to add to the hooks of the repository (D189,
  [Freshness: the setup](/spec/11b-freshness-setup.md)). CI still guards
  `development` and `main` (D121).
- One case still gives a conflict in `docs/ikarita/`: one branch removed
  a part and the other branch changed the same part. The repair is
  `ikarita map` and then `git commit` (D122,
  [Freshness: merges](/spec/11d-freshness-merges.md)).

# The tree that each command reads

| Command | The tree |
| --- | --- |
| `map`, `check`, `open`, `share` | The working folder: tracked files and untracked files that are not ignored ([The reader boundary](/spec/03a-reader-boundary.md)) |
| `hook pre-commit`, `hook pre-merge-commit` | The index of the commit that git makes (the file that `GIT_INDEX_FILE` names) |
| `hook post-commit`, `hook post-merge` | The tree of `HEAD` |

So a partial commit gets the map of the content that is in the commit, not
of the other changes in the working folder (D66).

**A page that git ignores (D1108).** The hook writes the `.gitignore` of the map
folder before `git add`, so a rule such as `lib/` of the repository ignores no
page ([The committed map](/spec/09a-committed-map.md), "The file .gitignore").
When a person ignores the whole folder, `git add` of a new page fails, and the
line of the hook names the rule.

# The git facts that the design uses

Each fact was seen in a real run. A builder must not design against them.

1. A `git add` that `pre-commit` makes goes into the commit, for
   `git commit`, `git commit -a`, `git commit -i <paths>`,
   `git commit <paths>` and `git commit --amend`. Git gives the hook the
   index of the commit in `GIT_INDEX_FILE`: `.git/index` (a relative path)
   for a plain commit, `<git dir>/index.lock` for `-a` and `-i`, and a
   temporary `<git dir>/next-index-<pid>.lock` for `<paths>`.
2. After `git commit <paths>`, the real index does not get what the hook
   added to the temporary index. `git status` then shows `MM` on each page
   that the hook changed: the staged page is the page before the commit.
   `post-commit` repairs this (below).
3. When nothing is staged, git runs `pre-commit` and then stops with
   "nothing to commit", also when the hook staged a new map. The new map
   stays staged, and the next `git commit` takes it.
4. A change of the index by `pre-merge-commit` is NOT in the merge commit:
   git writes the tree of the merge before it runs the hook. The change
   stays staged after the merge. So the merge commit gets the map only
   through `post-merge`, which replaces the merge commit (below).
5. `git merge` with no conflict runs `pre-merge-commit` and `post-merge`,
   never `pre-commit` or `post-commit`. A fast-forward runs only
   `post-merge`. `git merge --no-commit` and `--squash` run no commit hook;
   the later `git commit` runs `pre-commit`.
6. `git commit` refuses to start while a path is unmerged, before any hook.
7. `git cherry-pick` and `git revert` with no conflict, and each pick of
   `git rebase`, run `post-commit` but not `pre-commit`. After a conflict,
   `--continue` runs `pre-commit`. A change of `HEAD` by `post-commit`
   during a sequence of several commits (the folder `<git dir>/sequencer`
   exists) makes the sequence fail.
8. In a hook, the current folder is the top of the worktree, also when the
   commit starts in a sub-folder; `GIT_PREFIX` names the sub-folder. In a
   second worktree git also sets `GIT_DIR` (absolute) and no
   `GIT_WORK_TREE`. A git command run with this `GIT_DIR` in a different
   folder takes that folder as its worktree.

# The command `ikarita hook <event>`

Only two things call it (`11b`): the hook scripts of ikarita (also the
shared hook scripts that `ikarita hooks` writes, D189), and the line of
the warning `hook-line-needed` (`11b`) that a repository with its own
folder of hooks (`core.hooksPath`) or a hook manager adds to its hooks. `<event>` is
`pre-commit`, `pre-merge-commit`, `post-commit` or `post-merge`; the
arguments of git follow it. It reads no standard input, uses no network
and builds nothing (D59). It always exits 0 (D73). On success it prints
on standard error only the line of a replaced commit (`11e`), the
warning `foreign-file`, the note `version-raised` (`11c`), and at
`pre-commit` the notes of the block of `AGENTS.md` (D340) and of the
changed parts with no description (D341, D519). It does not read
`ikarita.toml`. It does not install, repair
or check hooks.

With `--json` (D57), standard output holds one JSON document
([The commands: JSON and messages](/spec/10d-commands-output.md)); the
lines on standard error do not change. A hook script never gives
`--json`; an agent or a test can.

## The start of each event

1. Keep the environment of git as it is. Never set or remove `GIT_DIR`
   or `GIT_WORK_TREE` for a git call of the hook. Never set or remove
   `GIT_INDEX_FILE` for a git call on the index of git (the index that
   git gave the hook, or the real index). A git call on a temporary
   index of the tool (the export of `13a`) sets `GIT_INDEX_FILE` to the
   absolute path of that temporary index.
2. Run every git call in the current folder of the hook (the top of the
   worktree). When `GIT_INDEX_FILE` is relative, make it absolute against
   that folder before any other step (fact 1, fact 8).
3. Each event but `post-merge` deletes the record `ikarita-merge` that a
   stopped merge left. Then stop with no output when the repository does
   not use ikarita: `docs/ikarita/README.md` does not exist in the
   working folder, or it has no key `x-ikarita-format` (`11b`).
4. Read `x-ikarita-version` of `docs/ikarita/README.md` (in `post-commit`
   and `post-merge` only when there is a commit to replace). When the tool
   is older, stop with the failure line of `tool-older`; when the key is
   not in the one exact form, of `version-unreadable` (`11c`).
5. Each git call has the limit of 60 seconds of
   [The command runner](/spec/03e-command-runner.md). The hook has no other
   time limit.

## The map of the index (pre-commit, pre-merge-commit)

1. Fast path: `git diff --quiet --no-ext-diff --ignore-submodules` exits 0,
   and `git ls-files -z --others --exclude-standard` prints nothing. Then
   the working folder is equal to the index: the readers read the working
   folder.
2. Else export the index with the steps of "The export" in
   [The compared point](/spec/13a-compared-point.md) (one function of the
   crate `ikarita-git`, which the hook and the change view both call),
   with one change:
   skip `git read-tree`, and use the index that `GIT_INDEX_FILE` names in
   place of `<tmp>/index`. The readers read `<tmp>/tree`.
3. Make the map ([The core: the map data](/spec/07a-core-map.md)). On an
   error, stop with its failure line. No file is written (D59).
4. Write the map files into `docs/ikarita/` of the working folder, and
   delete each file of ikarita that is not a map file, with the safety rule
   of [The committed map](/spec/09a-committed-map.md). In the hook, the
   files of the folder are the files of the index (`09a`).
5. Add the map to the index of `GIT_INDEX_FILE` with "The paths that
   ikarita adds" (below), so the map goes into the commit (fact 1).

## The paths that ikarita adds

The hook, and `map` after a conflict (`11d`), put only files of ikarita
into an index. They never add a foreign file (`09a`), and never run `git
add -A -- docs/ikarita`:

1. `M` = the path of each map file of the new map. `D` = the path of each
   file of ikarita that the index has under `docs/ikarita/` and that is not
   a map file (the files that this run deleted, or that were already
   absent from the working folder).
2. `git add --pathspec-from-file=<file> --pathspec-file-nul`, with paths
   of `M`, each ending with a NUL byte: only the ones that are not in the index, and the
   ones that this call prints (D1092). With no such path there is no `git add`:

   ```text
   git --literal-pathspecs diff-files --name-only -z --no-renames --no-relative --no-ext-diff -- docs/ikarita
   ```

   The bytes of each other map file are already in the index. `git add` compares each path with
   each file of the repository, so with all paths its time grows with the square of
   the map.
3. When `D` is not empty:
   `git rm --cached -q --ignore-unmatch --pathspec-from-file=<file> --pathspec-file-nul`
   with the paths of `D`.

`<file>` is a temporary file of the tool, outside the repository. Each
pathspec of the tool is literal (`git --literal-pathspecs`). A foreign
file stays in the index as it is; the hook prints its warning (below).

## pre-commit

1. The map of the index.
2. The block of `AGENTS.md` (D340), with the rule of `map`
   ([The commands: map and check](/spec/10b-commands-map-check.md), "The
   block of AGENTS.md"), not in CI and not with `IKARITA_NO_AGENTS` set.
   For each file that it writes (`AGENTS.md`, `CLAUDE.md`): when the
   bytes of the file in the working folder before the write are the bytes
   of the file in the index of the commit (or neither has the file), the
   hook puts the new bytes into that index (`git hash-object -w
   --no-filters`, then `git update-index --add --cacheinfo`, the mode of
   the index or `100644`), and prints
   `ikarita: wrote the block of ikarita in AGENTS.md: the rules for agents. It is in this commit.`
   Else the file has an edit of the person that is not staged: the hook
   never stages it, the new file stays in the working folder, and the
   hook prints
   `ikarita: wrote the block of ikarita in AGENTS.md, but AGENTS.md has other changes that are not staged, so it is not in this commit. Commit AGENTS.md.`
   The hook never runs `git add` on the file.
3. The notes of the parts that the commit touches and that have no
   description (D341): the change from `HEAD` to the index of the commit
   (`git diff --cached`, the index of `GIT_INDEX_FILE`), and the map of
   step 1 (`10b`, "The descriptions of the changed parts"). With no
   `HEAD`, each file of the index is new. When git fails, no note.

## pre-merge-commit

1. `B` = `git write-tree` (the merged tree, before the map).
2. The map of the index.
3. `A` = `git write-tree` (the merged tree with the map).
4. Write the line `<HEAD> <B> <A>` (full hashes, one space between) to the
   file `$(git rev-parse --git-path ikarita-merge)`. The path is in the git
   folder of the worktree, so two worktrees never share it.

## post-merge

The replacement of a merge commit (D120):

1. Read and delete the file `ikarita-merge`. When it does not exist, or the
   first argument is `1` (a squash), stop.
2. Replace `HEAD` with tree `A` (below) only when all are true:
   `git rev-parse -q --verify HEAD^2` succeeds (a merge commit);
   `HEAD^1` and `HEAD@{1}` are the recorded `<HEAD>`; `HEAD^{tree}` is
   `B`; `R` (below) has no `Fast-forward`. So the tool only replaces the
   merge commit that git made in this run, never one of a fast-forward.

## post-commit

The replacement after one cherry-pick or one revert (D120):

1. Repair the index after `git commit <paths>` (fact 2): when
   `git diff --cached --quiet HEAD -- docs/ikarita` exits 1, and on a
   temporary index of `HEAD` (`git read-tree HEAD`) `git diff --quiet`
   and `git ls-files --others --exclude-standard` show nothing under
   `docs/ikarita` that is in `HEAD` or in the real index (a new page
   counts; an untracked file does not), run `git reset -q HEAD -- <it>`. The tool does
   this for each path of the folder alone (D547): a staged file beside a
   page stays staged and does not stop the repair. A description file
   (29a) is repaired only when the commit of `HEAD` changed it.
   Then the CI job file: when the file of the real index differs from the
   file of `HEAD` only by the change that `pre-commit` made at the raise
   (the raise of `11c` on the file of the real index gives the bytes of
   `HEAD`), the real index gets the file of `HEAD`
   (`git update-index --cacheinfo`). Each other staged change stays
   (`11c`, "The CI job file in the index"). Then the same for
   `AGENTS.md` and `CLAUDE.md`, not with `IKARITA_NO_AGENTS` set or in
   CI: when the file of the real index with the block of the tool
   (D340) gives the bytes of `HEAD`, the real index gets the file of
   `HEAD`. So after `git commit <paths>` the block is in the commit, and
   `git status` shows no change of the file.
2. `R` = `git reflog -1 --no-show-signature --format=%gs HEAD` (no
   `log.*` setting changes it, `11e`). Continue only when `R` starts
   with `cherry-pick: ` or `revert: `, and none of
   `git rev-parse --git-path <name>` exists for `rebase-merge`,
   `rebase-apply` and `sequencer` (fact 7; a rebase is after v0, D107).
3. Make the map of `HEAD`: the export of
   [The compared point](/spec/13a-compared-point.md) for `HEAD`, the map,
   the map files written into `docs/ikarita/`. Then, on the temporary
   index of that export (`GIT_INDEX_FILE` set to it), "The paths that
   ikarita adds", the raised line of the CI job file when the map is of
   an older tool (`11c`), and `T` = `git write-tree`.
4. Replace `HEAD` with tree `T`, then "The paths that ikarita adds" on the
   real index, and the CI job file of step 1 when the hook raised the
   version. When one of these steps on the real index fails, the commit
   already has the map: the hook prints `index-not-updated` (below), not
   `hook-failed`.

## Replacing HEAD with a tree

[Freshness: replacing a commit](/spec/11e-freshness-replace.md)
specifies it (D120, D160): the same parents, message, author and
committer as the commit object, a signature again with the same key, a
check that the new commit differs only in its tree and its signature,
a reflog message that names the commit for an undo, and the note
`commit-replaced`. When the check fails, the hook replaces nothing and
prints `commit-not-replaced`.

# Speed

Measured on a repository of 5,200 files (24 MB), git 2.54.0, each time
with about 20 ms of overhead of the measurement: the two git calls of
the fast path about 25 ms each; the export of the index about 300 ms; a
`git add` of 200 changed pages about 25 ms (130 ms the first time); `git
write-tree` and `git read-tree` about 22 ms. The readers take the rest.
No time limit other than the 60 seconds of each call is necessary.

# Failures of a hook

When the hook cannot make or write the map, it prints ONE line to standard
error, the commit passes with the old map (D73), and the hook exits 0. It
prints no detail line. The line has the one form of
[The commands: JSON and messages](/spec/10d-commands-output.md), which
owns each text:

```text
ikarita: the map was not updated: <reason>. Run "ikarita map" for the details, then commit.
```

`<reason>` is the reason of the error that `map` gives in the same case
(the tables of `10d`; for a message that is one whole text, the text up
to the first `. `). `ikarita map` then prints the whole message, with
its repair and its detail lines. A final `.` of `<reason>` (the message
of git often has one) is removed, so the line has one period. Examples:

| Failure | The line |
| --- | --- |
| `go list` fails (D59) | `ikarita: the map was not updated: "go list" failed in tools/sync: <message>. Run "ikarita map" for the details, then commit.` |
| The tool is older than the map | `ikarita: the map was not updated: the map was made by ikarita 0.3.0, and this is ikarita 0.2.1. Run "ikarita map" for the details, then commit.` |
| No write access | `ikarita: the map was not updated: docs/ikarita/README.md cannot be written (<system message>). Run "ikarita map" for the details, then commit.` |
| The replacement of a commit fails (`commit-not-replaced`) | `ikarita: the commit <short> has an old map: <reason>. Run "ikarita map" and commit.` |
| The commit was replaced, then a step on the real index fails (`index-not-updated`, for example a lock of the index) | `ikarita: the commit <short new> has the map, but the index still has the old map: <reason>. Run "git reset -q -- docs/ikarita".` (with `.github/workflows/ikarita.yml` after `docs/ikarita` when the hook raised the version) |
| `ikarita` is not found (the script, `11b`) | `ikarita: the map was not updated: the command "ikarita" was not found in your PATH (a folder of this repository does not count). Install it, then run "ikarita map" and commit.` |

A file in `docs/ikarita/` that ikarita did not make does not stop the
hook. The hook writes the map, keeps the file, does not add it, and prints
the warning `foreign-file` of `10d`:
`ikarita: docs/ikarita/<file> was not made by ikarita. Move it out of docs/ikarita/: ikarita owns this folder.`

# Which git events give a right map

"Right" = the new commit holds the map of its code. Each row is a test
(`11c`).

| Git event | Hooks of ikarita that run | Right map | If not, what protects |
| --- | --- | --- | --- |
| `git commit`, `-a`, `-i <paths>` | pre-commit, post-commit | yes | — |
| `git commit <paths>` | pre-commit (temporary index), post-commit repairs the real index | yes | — |
| `git commit --amend` | pre-commit, post-commit | yes | — |
| Commit started in a sub-folder or a second worktree | pre-commit, post-commit | yes | — |
| `git commit` with nothing staged and an old map | pre-commit; git stops (fact 3) | no commit | The map stays staged; the next commit takes it |
| A commit that aborts (empty message) | pre-commit | no commit | The pages stay written; the next commit makes them again |
| `git commit --no-verify` | post-commit (nothing to do) | no | The guard; the next normal commit repairs it |
| `git merge`, fast-forward (also `git pull`) | post-merge (nothing to do) | as the commit of the other branch | The guard checked that commit |
| `git merge` with no conflict, `--no-ff` or two parents (also `git pull`) | pre-merge-commit, post-merge replaces the merge commit (D120) | yes | — |
| `git merge --no-verify` | post-merge (no record; with an old record of the same merge, it replaces the commit, and the map is right: the tree is the same merge) | no (a known case: yes) | The guard |
| A merge with a conflict, resolved, then `git commit` | pre-commit, post-commit | yes | — |
| `git merge --no-commit` or `--squash`, then `git commit` | pre-commit, post-commit | yes | — |
| `git cherry-pick <one>`, `git revert <one>` | post-commit replaces the commit (D120) | yes | — |
| `cherry-pick` or `revert` with a conflict, then `--continue` | pre-commit, post-commit | yes | — |
| `cherry-pick` or `revert` of several commits | post-commit (skips: sequencer, D120) | no | The guard |
| `git rebase`, `git rebase -i`, `git pull --rebase` | post-commit (skips: rebase, D120) | no (D107) | The guard; repair: `ikarita map` and a commit (D68) |
| `git stash`, `git stash pop` | none | no commit on a branch | — |
| A merge on GitHub | none | not known | The guard (D68) |
| Any commit in a clone with `core.hooksPath` whose hooks do not call `ikarita hook` | none of ikarita | no | The line `hooks-missing` at each `map` and `check`, which names `ikarita hooks` (D188); the guard (D121) |
| A commit in a repository with no map, with the shared hooks of ikarita in its `core.hooksPath` (D189) | the shared scripts; their part of ikarita does not run | no map to update | — |

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D10, D13 | The rule |
| D57 | The command `ikarita hook <event>` (`--json`) |
| D59 | The rule; The command `ikarita hook <event>` |
| D66 | The rule; The tree that each command reads |
| D67 | The rule; The command; Which git events give a right map |
| D120 | The rule; post-merge; post-commit; Replacing HEAD with a tree (`11e`); Which git events give a right map |
| D160 | Replacing HEAD with a tree (`11e`) |
| D121 | The rule; Which git events give a right map |
| D188, D189 | The rule; The command `ikarita hook <event>`; Which git events give a right map |
| D122 | The paths that ikarita adds (the repair of [Freshness: merges](/spec/11d-freshness-merges.md)) |
| D68 | The rule; Which git events give a right map |
| D73 | Failures of a hook |
| D340 | The command `ikarita hook <event>`; pre-commit (step 2); post-commit (step 1) |
| D341, D342 | The rule; pre-commit (step 3) |
| D107 | post-commit; Which git events give a right map |

# Related

- [Freshness: the setup](/spec/11b-freshness-setup.md)
- [Freshness: the CI job and the versions](/spec/11c-freshness-ci.md)
- [Freshness: merges](/spec/11d-freshness-merges.md)
- [Freshness: replacing a commit](/spec/11e-freshness-replace.md)
- [The committed map](/spec/09a-committed-map.md)
- [The reader boundary](/spec/03a-reader-boundary.md)
- [The command runner](/spec/03e-command-runner.md)
- [The core: the map data](/spec/07a-core-map.md)
- [The commands: JSON and messages](/spec/10d-commands-output.md)
- [The compared point](/spec/13a-compared-point.md)
