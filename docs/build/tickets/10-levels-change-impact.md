---
type: Ticket
title: "Levels, change and impact"
description: "Builds the levels, the change and the impact in the core."
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["09"]
x-ikarita-milestone: "M1"
tags: [ikarita, build, m1]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T17:05:04+09:00" }
---

## Question

Build the levels, the change between two maps and the impact of a part in
the core, with the reference walk that the tests use.

This is step 10 of [the build order](/spec/16c-build-order.md), in
milestone M1 of [the build map](/build/map.md).

## Spec files

- [The core: levels](/spec/07b-core-levels.md) (`07b`)
- [The core: the change](/spec/07c-core-change.md) (`07c`)
- [The core: the impact](/spec/07d-core-impact.md) (`07d`)
- [The core: the tests of the change](/spec/07f-core-change-tests.md) (`07f`)

## Blocked by

- [The patterns](/build/tickets/09-patterns.md)

## Acceptance

- also the reference walk of [`07d`](/spec/07d-core-impact.md) in the core
  crate, used only by the tests.

## Checks

- `expected/change.json` of `example-shop` against `example-shop-before`,
  and of `example-fleet` against `example-fleet-before`; each case of the
  tests of [`07f`](/spec/07f-core-change-tests.md); the impact table of
  [`07d`](/spec/07d-core-impact.md) and its other cases; the neighbours
  and the home of [`07b`](/spec/07b-core-levels.md) on `example-shop`.

## Expected files

- `expected/change.json` of each pair; `expected/impact.json` of each
  example.

## Answer

Resolved 2026-12-13, on the branch `feat/step-10-levels`, merged into
`feat/m1-map-and-check` after the review of the lead and of a review
worker.

- In `ikarita-core`: the levels and their lines (D50), `LevelPicture`
  with its bands, `LevelFacts`, home, the neighbours with the indirect
  counts, the change between two maps (new, removed, changed, changed
  inside, may be affected, description not updated, the items, the
  lines, the counts), and the reference walk of the impact view, only
  for the tests.
- The change data of `example-shop` matches the table of `07f` exactly.
  The example `change-cases` covers each case of `07f`, also a part that
  moved to a new parent.
- Spec corrections in `07b`, `07c`, `08a`, `03d` and `16a`: a new part is
  never changed inside; a moved part is a removed box on its old level,
  so the boxes of now never move; the definition of a box of now.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
