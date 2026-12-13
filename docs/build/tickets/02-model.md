---
type: Ticket
title: "The model"
description: "Builds the types of the map data, their JSON writer and reader, the stable names and the types of the reader boundary."
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["01"]
x-ikarita-milestone: "M1"
tags: [ikarita, build, m1]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T11:41:40+09:00" }
---

## Question

Build the model: the types of the map data, the JSON writer and reader,
the grammar of the stable names, and the types that a reader gives to the
core.

This is step 2 of [the build order](/spec/16c-build-order.md), in
milestone M1 of [the build map](/build/map.md).

## Spec files

- [The parts](/spec/02a-parts.md) (`02a`)
- [The content of a part](/spec/02b-part-content.md) (`02b`)
- [The map data](/spec/02c-map-data.md) (`02c`)
- [The stable names](/spec/02d-stable-names.md) (`02d`)
- [The reader boundary](/spec/03a-reader-boundary.md) (`03a`)

## Blocked by

- [The workspace](/build/tickets/01-workspace.md)

## Acceptance

- the types of the map data, its JSON writer and reader, the grammar of
  the stable names, the types of the reader boundary.

## Checks

- unit tests: the example of [`02e`](/spec/02e-map-data-example.md) is
  written byte for byte, read back and written again with the same bytes;
  each case of the grammar of [`02d`](/spec/02d-stable-names.md); each
  rule of escape of [`02c`](/spec/02c-map-data.md).

## Expected files

None named in `16c`.

## Answer

Resolved 2026-12-13, on the branch `feat/step-02-model`, merged into
`feat/m1-map-and-check` after the review of the lead and of two review
workers.

- The types of the map data in `ikarita-model`, their JSON form, their
  order and their checks (`Map::sort`, `Map::check`), the stable names
  with a typed qualifier, and the types of the reader boundary and of the
  command runner. 90 tests.
- The JSON example of `02e` is written byte for byte, read back and
  written again; the test reads the expected bytes from the spec file.
- Spec correction in `03a`: a text sorts in byte order, and a machine
  value in the order of its table; `SameStableName.places` holds the
  `code` place of each part.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
