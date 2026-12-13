---
type: Ticket
title: "The Rust reader: relations"
description: "Builds the relations of the Rust reader and writes the example repositories example-shop and example-shop-before."
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["05"]
x-ikarita-milestone: "M1"
tags: [ikarita, build, m1]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T14:06:42+09:00" }
---

## Question

Build the relations of the Rust reader. Write the example repositories
`example-shop` and `example-shop-before`, and check the relations between
their crates.

This is step 6 of [the build order](/spec/16c-build-order.md), in
milestone M1 of [the build map](/build/map.md).

## Spec files

- [The Rust reader: relations](/spec/04c-rust-relations.md) (`04c`)

## Blocked by

- [The Rust reader: crates and modules](/build/tickets/05-rust-reader-crates-modules.md)

## Acceptance

No separate line in `16c`. The checks below are the acceptance.

## Checks

- the example `rust-uses`. The step writes the files of `example-shop` and
  `example-shop-before`; a test of this step checks the relations between
  the crates of `example-shop` from the facts of the Rust reader, with no
  expected file. Their `expected/map.json` waits for step 9.

## Expected files

- `expected/map.json` of `rust-uses`.

## Answer

Resolved 2026-12-13, on the branch `feat/step-06-rust-relations`, merged
into `feat/m1-map-and-check` after the review of the lead and of two
review workers.

- The relations of the Rust reader: Cargo dependencies, `use` lines and
  paths with the alias table, and binding names as `toName` (the join
  waits for step 8). The examples `rust-uses`, `example-shop` and
  `example-shop-before`; the tests with no `cargo` and no `go` run on
  `example-shop`.
- Hostile input stays linear and never aborts: each alias is resolved
  one time (a cycle gives no relation), modules have numbers with child
  maps, containment is checked once for each pair, and a scan of the
  tokens before the parse treats a file deeper than the limits as a file
  with a syntax error. The measured overflow of each form is in `04b`.
- Spec corrections in `04a`, `04b` and `04c`.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
