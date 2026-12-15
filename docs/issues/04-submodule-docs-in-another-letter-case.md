---
type: Issue
title: "A submodule at Docs in another letter case is not seen"
description: "On a disk that ignores the letter case, a submodule at Docs that is not checked out did not block the map: ikarita map wrote into its folder. Fixed with option 2 (D165): the gitlinks are compared with the map folders by the folder on the disk. Closed on 2026-12-16."
x-ikarita-issue-status: closed
x-ikarita-milestone: "M5"
tags: [ikarita, issue, m5, commands, git]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-16T00:18:16+09:00" }
---

Found on 2026-12-14 in the verification of the fix that makes another
git repository at `docs` block the map
([The committed map](/spec/09a-committed-map.md), the safety rule,
step 1). **Closed on 2026-12-16 by D165** of
[the decisions](/decisions.md), before step 21,
[the release](/build/tickets/21-release.md). It is kept here so that
nobody opens it again.

## How it is settled

Option 2: **fix**, test first. The tool asks git for each gitlink at
`docs` or below it in any letter case (`git ls-files -z --stage --
:(top,literal,icase)docs`, with no global pathspec magic), and compares
each with `docs`, `docs/ikarita` and the folders inside it by the
folder on the disk (the same device and inode), not by the bytes
([the committed map](/spec/09a-committed-map.md), the safety rule,
step 1). When the folder of the submodule was deleted, the tool asks the
disk whether it ignores the letter case (`.GIT` and `.git` of the root
are one entry). So on macOS a submodule at `Docs`, `DOCS`,
`Docs/Ikarita` or inside `DOCS/IKARITA/`, checked out or not, stops
`map` with `map-folder-blocked`, and the message names its path in the
index. On a disk that keeps the letter case (Linux), `Docs` and `docs`
are two folders, and a submodule at `Docs` does not block a map at
`docs`. The tests are in `tests/commands/other_repository_case.rs`
(one test for each kind of disk) and in the gitlinks tests of the git
crate.

## What happens

All of these must be true:

- the disk ignores the letter case (the default on macOS and Windows);
- the repository has a submodule at `Docs`, `DOCS` or another letter
  case of `docs`;
- the submodule is not checked out (a clone without
  `--recurse-submodules`), so its folder is empty and holds no `.git`.

Then `ikarita map` exits 0 and writes the map files into the empty
folder of the submodule. git does not show them in `git status`, and
they cannot be committed. `ikarita check` says that the repository has
no map yet, exit 1. No message names the cause.

When the submodule is checked out, its folder holds `.git`, and `map`
stops with `map-folder-blocked` as the spec says.

## The cause

The tool asks git for the gitlinks of the index below `docs`
(`git --literal-pathspecs ls-files --stage -- docs`) and compares each
path with `docs` and `docs/ikarita` byte for byte. git answers with the
path as the index has it (`Docs`), so nothing is equal.

## Options

1. **Accept.** The case is rare, and nothing of the person is lost: the
   tool only adds files to an empty folder.
2. **Fix.** Ask git for all gitlinks at the top level and compare them
   with the folder on the disk (the same folder as `docs`, not the same
   bytes). The warning `map-file-case` of
   [the command output](/spec/10d-commands-output.md) already knows the
   problem of the letter case for map files.

## Related

- [The commands map and check](/spec/10b-commands-map-check.md)
- [Audit of milestone M1](/audit/2026-12-13-m1-audit.md)
