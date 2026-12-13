---
type: Ticket
title: "The Rust reader: crates and modules"
description: "Builds the Rust reader for crates, outputs, tags, the module tree, descriptions and files."
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["03", "04"]
x-ikarita-milestone: "M1"
tags: [ikarita, build, m1]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T11:04:15+09:00" }
---

## Question

Build the first half of the Rust reader: the crates, their outputs and
tags, the module tree, the descriptions, the files, and the token scan of
a file with a syntax error.

This is step 5 of [the build order](/spec/16c-build-order.md), in
milestone M1 of [the build map](/build/map.md).

## Spec files

- [The Rust reader: files, cargo, crates and tags](/spec/04a-rust-reader.md) (`04a`)
- [The Rust reader: modules, descriptions and files](/spec/04b-rust-modules.md) (`04b`)

## Blocked by

- [The command runner](/build/tickets/03-command-runner.md)
- [The core: from the facts to the map data](/build/tickets/04-core-map-data.md)

## Acceptance

- the crates, the outputs, the tags, the module tree, the descriptions,
  the files, the token scan of a file with a syntax error.

## Checks

- the examples `rust-one-crate`, `rust-lib-and-bins`, `rust-bin-only`,
  `rust-module-files`, `rust-inline-module`, `rust-cfg-modules`,
  `rust-tests-not-parts`, `rust-workspace`, `rust-same-package-name`,
  `rust-outputs`, `rust-descriptions`, `rust-syntax-error`,
  `rust-broken-manifest`; the test with no `cargo`.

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
