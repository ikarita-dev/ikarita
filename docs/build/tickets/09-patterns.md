---
type: Ticket
title: "The patterns"
description: "Builds the entry-point patterns of Rust and Go and fixes the complete map data of the large example repositories."
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["08"]
x-ikarita-milestone: "M1"
tags: [ikarita, build, m1]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T16:01:08+09:00" }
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

Resolved 2026-12-13, on the branch `feat/step-09-patterns`, merged into
`feat/m1-map-and-check` after the review of the lead and of two review
workers.

- The six Rust patterns and the three Go patterns, each a separate small
  unit with its own example (D79), and the entries of each case.
- Each pattern has a budget for each unit (20 000 items, 2 MiB of label
  bytes, 1 000 000 steps). A pattern that stops gives the entry `entries
  of <id> over the limit of the map`, so the map says where it is not
  complete. The syntax trees stay in memory only for a crate that uses a
  pattern library.
- The complete expected maps of `example-shop`, `example-fleet` and their
  pairs. `example-fleet` has 154 parts and 140 relations on level 1.
- Spec corrections in `03b`, `03c`, `04d`, `05a` and `05c`.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
