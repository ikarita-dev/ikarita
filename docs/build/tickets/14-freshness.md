---
type: Ticket
title: "Freshness"
description: "Builds the git hooks, their installation, the CI job file and the hook command that keep the committed map current."
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["13"]
x-ikarita-milestone: "M2"
tags: [ikarita, build, m2]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-14T23:23:34+09:00" }
---

## Question

Build freshness: the hook scripts and their installation, the repair in
each clone, the warning for `core.hooksPath`, the merge setting, the CI
job file, `ikarita hook <event>`, the replacement of a commit, the repair
of a conflict, and the export of a tree.

This is step 14 of [the build order](/spec/16c-build-order.md), in
milestone M2 of [the build map](/build/map.md).

## Spec files

- [Freshness: the hooks](/spec/11a-freshness-hooks.md) (`11a`)
- [Freshness: the setup and the check of the hooks](/spec/11b-freshness-setup.md) (`11b`)
- [Freshness: the CI job, the versions and the tests](/spec/11c-freshness-ci.md) (`11c`)
- [Freshness: merges](/spec/11d-freshness-merges.md) (`11d`)
- [The commands: open, skill, share and hook](/spec/10c-commands-open-skill.md) (`10c`)
- [The change view: now, the looks and the compared point](/spec/13a-compared-point.md) (`13a`)

## Blocked by

- [git, map and check](/build/tickets/13-git-map-check.md)

## Acceptance

- the hook scripts, their installation, the repair in each clone, the
  warning at each run for `core.hooksPath` (D121), the merge setting, the
  CI job file, the versions, `ikarita hook <event>`, `ikarita hook <event>
  --json` (the result `hook { event, files, replaced, warnings }` of
  [`10d`](/spec/10d-commands-output.md)), the replacement of a commit
  (D120), the repair of a conflict (D122); the export of a tree, as a
  function of `ikarita-git`, which step 16 uses again.

## Checks

- the tests of [`11c`](/spec/11c-freshness-ci.md) and the tests of `hook`
  in [`10e`](/spec/10e-commands-tests.md): each git event, each merge
  case, each git fact, the installation, the setup lines, the CI job file
  for a Rust, a Go and a mixed repository, the versions; the tests of the
  export of [`13a`](/spec/13a-compared-point.md).

## Expected files

None named in `16c`.

## Answer

Resolved 2026-12-14, on the branch `feat/step-14-freshness` (from the
milestone branch `feat/m2-freshness-skill`), for the review of the lead.

- `ikarita-git`: the export of a tree (13a) for a commit and for an
  index, with each filter turned off and its folder deleted at the end
  and on a signal; the paths that the tool adds (literal pathspecs from a
  temporary file); the replacement of `HEAD` with a tree (D120); the git
  paths, the setting and the revisions of the hooks.
- `ikarita hook <event>` with `--json`: the map of the index (the fast
  path or the export), the record of `pre-merge-commit`, the replacement
  of a merge commit and of one cherry-pick or one revert, the repair of
  the index after `git commit <paths>`, the failure line. It always
  exits 0.
- The setup: the hook scripts (the text of `11b` byte for byte), their
  installation with the kept hook, the merge setting, the check of the
  hooks with husky, lefthook and the pre-commit framework (D121), the
  setup of the first map (also in CI), the CI job file for Rust and Go,
  `version-raised`, and the repair of a conflict by `map` (D122).
- The tests of `11c` and `10e` in `tests/freshness/` (57 tests with real
  git: each git event, each merge case, each git fact, the installation,
  the setup, the CI job file, the versions, the hook), and the tests of
  the export in `ikarita-git`. The job `git-2.31` runs them.
- The rules that the spec did not give are now in `10c`, `11a`, `11b`,
  `11c` and `13a`.
- The lead decided the one open question: after `git commit <paths>`,
  `post-commit` compares the working folder with a temporary index of
  `HEAD`, so a new page is repaired too (`11a`, step 1; tested: the
  status is clean, and a next commit with `--no-verify` keeps the page).
- The review of the lead found six defects, each fixed test first: a
  stale record of a merge no longer replaces a fast-forward (D120); a
  hooks folder that is a symbolic link gets no write; a kept hook is
  kept as `before-ikarita/<event>`, so a dispatcher still sees its name,
  and an older kept hook moves to `<event>.<n>`; a commit with a header
  that `commit-tree` drops (`mergetag`) is not replaced; the export
  compares real paths; the repair after `git commit <paths>` ignores an
  untracked file; `tool-older` is one line for each commit.
- The re-review found four more, each fixed test first: a kept link to
  another event's hook names the kept copy; the stale record is deleted
  also where ikarita is not used; links compare by their text; a failed
  write of the script moves the kept hook back. A merge with
  `--no-verify` and an old record of the same merge is a known case in
  the table of `11a` (the map is right).

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
