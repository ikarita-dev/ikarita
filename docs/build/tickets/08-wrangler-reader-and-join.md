---
type: Ticket
title: "The Wrangler reader and the join"
description: "Builds the Wrangler reader for data stores and the join of the facts of two readers by a shared name."
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["06", "07"]
x-ikarita-milestone: "M1"
tags: [ikarita, build, m1]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T11:04:15+09:00" }
---

## Question

Build the Wrangler reader, which finds the data stores, and the join in
the core, which connects the facts of two readers by a shared name.

This is step 8 of [the build order](/spec/16c-build-order.md), in
milestone M1 of [the build map](/build/map.md).

## Spec files

- [The Wrangler reader: files, parse and fields](/spec/06a-wrangler-reader.md) (`06a`)
- [The Wrangler reader: data stores](/spec/06b-wrangler-stores.md) (`06b`)
- [The core: the join by a shared name](/spec/07e-core-join.md) (`07e`)

## Blocked by

- [The Rust reader: relations](/build/tickets/06-rust-reader-relations.md)
- [The Go reader](/build/tickets/07-go-reader.md)

## Acceptance

No separate line in `16c`. The checks below are the acceptance.

## Checks

- each example `wrangler-*`; `mixed-root-folder`, `mixed-binding-join`.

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
