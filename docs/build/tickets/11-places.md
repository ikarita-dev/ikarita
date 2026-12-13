---
type: Ticket
title: "The places"
description: "Builds the calculation of the places of the boxes, the rows and the lines."
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["10"]
x-ikarita-milestone: "M1"
tags: [ikarita, build, m1]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T11:04:15+09:00" }
---

## Question

Build the places: the boxes and rows of each level, and the lines between
them.

This is step 11 of [the build order](/spec/16c-build-order.md), in
milestone M1 of [the build map](/build/map.md).

## Spec files

- [The places: boxes and rows](/spec/08a-places-rows.md) (`08a`)
- [The places: lines](/spec/08b-places-lines.md) (`08b`)

## Blocked by

- [Levels, change and impact](/build/tickets/10-levels-change-impact.md)

## Acceptance

No separate line in `16c`. The checks below are the acceptance.

## Checks

- `expected/places.json` of `example-shop` and `example-fleet` (each with
  the compared map of its `-before` example), and of each example
  `places-*`; the six checks of the tests of
  [`08b`](/spec/08b-places-lines.md).

## Expected files

- `expected/places.json` of each example.

## Answer

Not resolved yet.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
