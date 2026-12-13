---
type: Ticket
title: "The pages of the committed map"
description: "Builds the bytes of each file of the committed map in memory."
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["11"]
x-ikarita-milestone: "M1"
tags: [ikarita, build, m1]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T11:04:15+09:00" }
---

## Question

Build the pages of the committed map: `ikarita-core` makes the bytes of
each map file in memory, with the Mermaid pictures, the rows and the
links.

This is step 12 of [the build order](/spec/16c-build-order.md), in
milestone M1 of [the build map](/build/map.md).

## Spec files

- [The committed map: folder, file names and header](/spec/09a-committed-map.md) (`09a`)
- [The committed map: words, pictures, rows and bytes](/spec/09b-committed-map-pictures.md) (`09b`)
- [The committed map: links, text from the code and the pages](/spec/09c-committed-map-pages.md) (`09c`)
- [The committed map: examples](/spec/09d-committed-map-examples.md) (`09d`)
- [The committed map: more examples and the tests](/spec/09e-committed-map-tests.md) (`09e`)

## Blocked by

- [The places](/build/tickets/11-places.md)

## Acceptance

- the bytes of each map file, made in memory by `ikarita-core`.

## Checks

- `expected/docs/ikarita/` of each example; the four pages of
  [`09d`](/spec/09d-committed-map-examples.md) and
  [`09e`](/spec/09e-committed-map-tests.md) byte for byte; the examples
  `committed-map-names`, `committed-map-descriptions`,
  `committed-map-limit`; the byte rules and the links of
  [`09e`](/spec/09e-committed-map-tests.md).

## Expected files

- `expected/docs/ikarita/` of each example, and `expected/messages.txt`
  where [`09e`](/spec/09e-committed-map-tests.md) asks for it.

## Answer

Not resolved yet.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
