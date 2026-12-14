---
type: Issue
title: "A submodule at Docs in another letter case is not seen"
description: "On a disk that ignores the letter case, a submodule at Docs that is not checked out does not block the map: ikarita map writes into its folder. Rare. Decide before the release (milestone M5): fix or accept."
x-ikarita-issue-status: open
x-ikarita-milestone: "M5"
tags: [ikarita, issue, m5, commands, git]
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-14T21:03:51+09:00" }
---

Found on 2026-12-14 in the verification of the fix that makes another
git repository at `docs` block the map
([The committed map](/spec/09a-committed-map.md), the safety rule,
step 1). **Decide before step 21,
[the release](/build/tickets/21-release.md): fix it or accept it.**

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
