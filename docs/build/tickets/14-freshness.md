---
type: Ticket
title: "Freshness"
description: "Builds the git hooks, their installation, the CI job file and the hook command that keep the committed map current."
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["13"]
x-ikarita-milestone: "M2"
tags: [ikarita, build, m2]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T11:04:15+09:00" }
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

Not resolved yet.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
