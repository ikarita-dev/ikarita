---
type: Ticket
title: "The core: from the facts to the map data"
description: "Builds the part of the core that turns the facts of the readers into the map data, and the harness of the example tests."
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["02"]
x-ikarita-milestone: "M1"
tags: [ikarita, build, m1]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T12:07:20+09:00" }
---

## Question

Build the core from the facts to the map data: the run of the readers, the
check of the facts, the merge of the relations, the descriptions, the
files and their hashes, and the sort. Also build the test harness that
compares the example repositories with their expected files.

This is step 4 of [the build order](/spec/16c-build-order.md), in
milestone M1 of [the build map](/build/map.md).

## Spec files

- [The core: from the facts to the map data](/spec/07a-core-map.md) (`07a`)
- [The content of a part](/spec/02b-part-content.md) (`02b`)
- [Adding a reader and the example repositories](/spec/03b-example-repositories.md) (`03b`)
- [The core: the join by a shared name](/spec/07e-core-join.md) (`07e`): not in this step. The join of
  `07e` waits for step 8 ([the build order](/spec/16c-build-order.md),
  step 4).

## Blocked by

- [The model](/build/tickets/02-model.md)

## Acceptance

- the run of the readers, the check of the facts, the merge of the
  relations, the descriptions, the files and their hashes, `notLookedFor`,
  the sort; the test harness of `tests/examples.rs` for
  `expected/map.json` and `expected/error.txt`.

## Checks

- unit tests with facts made in the test: each rule of the merge, the
  owner of a file, the hash of a span, each internal error of the check of
  the facts, `NothingToMap`; the harness does not compare an expected file
  that does not exist.

## Expected files

None named in `16c`.

## Answer

Not resolved yet.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
