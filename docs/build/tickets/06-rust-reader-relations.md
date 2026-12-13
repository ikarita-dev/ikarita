---
type: Ticket
title: "The Rust reader: relations"
description: "Builds the relations of the Rust reader and writes the example repositories example-shop and example-shop-before."
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["05"]
x-ikarita-milestone: "M1"
tags: [ikarita, build, m1]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T11:04:15+09:00" }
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

Not resolved yet.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
