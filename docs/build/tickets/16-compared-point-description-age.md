---
type: Ticket
title: "The compared point and the age of a description"
description: "Builds the looks, the compared point of the change view and the age of each description."
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["14"]
x-ikarita-milestone: "M3"
tags: [ikarita, build, m3]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T11:04:15+09:00" }
---

## Question

Build the compared point of the change view (the looks, the default rule,
`--since`, the export and the cache) and the age of each description.

This is step 16 of [the build order](/spec/16c-build-order.md), in
milestone M3 of [the build map](/build/map.md).

## Spec files

- [The change view: now, the looks and the compared point](/spec/13a-compared-point.md) (`13a`)
- [The change view: the age of a description, and the snapshot](/spec/13b-description-age.md) (`13b`)

## Blocked by

- [Freshness](/build/tickets/14-freshness.md)

## Acceptance

No separate line in `16c`. The checks below are the acceptance.

## Checks

- tests with real git repositories: the looks (through the library
  function that `open` calls to record a look), the default rule after a
  commit, a merge and a rebase, `--since`, the export of a tree with a
  filter and with Git LFS, the cache, an old tree that cannot be read; the
  age of each description, a description that is not committed, the time
  limit of a git call.

## Expected files

None named in `16c`.

## Answer

Not resolved yet.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
