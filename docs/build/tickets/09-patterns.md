---
type: Ticket
title: "The patterns"
description: "Builds the entry-point patterns of Rust and Go and fixes the complete map data of the large example repositories."
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["08"]
x-ikarita-milestone: "M1"
tags: [ikarita, build, m1]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T11:04:15+09:00" }
---

## Question

Build the entry-point patterns of Rust and Go. Write `example-fleet` and
`example-fleet-before`, and fix the complete `map.json` of the four large
example repositories.

This is step 9 of [the build order](/spec/16c-build-order.md), in
milestone M1 of [the build map](/build/map.md).

## Spec files

- [The patterns](/spec/03c-patterns.md) (`03c`)
- [The Rust reader: entry-point patterns](/spec/04d-rust-patterns.md) (`04d`)
- [The Go reader: entry-point patterns and what it did not look for](/spec/05c-go-patterns.md) (`05c`)

## Blocked by

- [The Wrangler reader and the join](/build/tickets/08-wrangler-reader-and-join.md)

## Acceptance

No separate line in `16c`. The checks below are the acceptance.

## Checks

- each example `rust-pattern-*` and `go-pattern-*`; the complete
  `map.json` of `example-shop`, `example-shop-before`, `example-fleet` and
  `example-fleet-before`; the time of `example-fleet`
  ([`16b`](/spec/16b-tests-release.md)). The step writes the files of
  `example-fleet` and `example-fleet-before`.

## Expected files

- `expected/map.json` of each example of this step, and of `example-shop`,
  `example-shop-before`, `example-fleet` and `example-fleet-before`.

## Answer

Not resolved yet.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
