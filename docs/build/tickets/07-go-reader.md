---
type: Ticket
title: "The Go reader"
description: "Builds the Go reader for Go modules, Go packages, descriptions, imports and tags."
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["04"]
x-ikarita-milestone: "M1"
tags: [ikarita, build, m1]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T12:56:29+09:00" }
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

Resolved 2026-12-13, on the branch `feat/step-07-go-reader`, merged into
`feat/m1-map-and-check` after the review of the lead and of a review
worker.

- `ikarita-reader-go`: the Go modules, the packages with their short
  path, the descriptions, the `go-import` relations, the tags and the
  entries of `notLookedFor`, with the real `go list` and a parse with
  `tree-sitter` 0.26 and `tree-sitter-go` 0.25.
- 12 examples `go-*` with their expected files, and the test with no
  `go`. A module with 2 000 packages and 20 000 files maps in about 6 s.
- The second call is `go list -e -find`, so `go` never reads the sources
  of a `replace` target outside the tree.
- Spec corrections in `05a`, `05b`, `05c`, `02b`, `03d`, `03e` and
  `16d`: the place of a doc comment, a folder that `go` refuses, the
  flag `-find`, the pinned versions of `tree-sitter`.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
