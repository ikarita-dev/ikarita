---
type: Ticket
title: "The Go reader"
description: "Builds the Go reader for Go modules, Go packages, descriptions, imports and tags."
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["04"]
x-ikarita-milestone: "M1"
tags: [ikarita, build, m1]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T11:04:15+09:00" }
---

## Question

Build the Go reader: the Go modules, the Go packages, their descriptions,
imports and tags.

This is step 7 of [the build order](/spec/16c-build-order.md), in
milestone M1 of [the build map](/build/map.md).

## Spec files

- [The Go reader: files, go, Go modules and Go packages](/spec/05a-go-reader.md) (`05a`)
- [The Go reader: descriptions, relations and tags](/spec/05b-go-content.md) (`05b`)

## Blocked by

- [The core: from the facts to the map data](/build/tickets/04-core-map-data.md)

## Acceptance

No separate line in `16c`. The checks below are the acceptance.

## Checks

- the examples `go-root-module`, `go-nested-modules`,
  `go-test-only-package`, `go-descriptions`, `go-broken-manifest`,
  `go-build-constraints`, `go-skipped-folders`, `go-imports`,
  `go-syntax-error`, `go-two-package-names`, `go-module-no-packages`,
  `go-tags`; the test with no `go`.

## Expected files

- `expected/map.json` or `expected/error.txt` of each example of this
  step.

## Answer

Not resolved yet.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
