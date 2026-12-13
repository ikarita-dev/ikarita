---
type: Ticket
title: "The Wrangler reader and the join"
description: "Builds the Wrangler reader for data stores and the join of the facts of two readers by a shared name."
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["06", "07"]
x-ikarita-milestone: "M1"
tags: [ikarita, build, m1]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T14:45:55+09:00" }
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

Resolved 2026-12-13, on the branch `feat/step-08-wrangler-join`, merged
into `feat/m1-map-and-check` after the review of the lead and of two
review workers.

- `ikarita-reader-wrangler`: the Wrangler files (TOML with `toml_edit`,
  JSON and JSONC with ikarita's own parser), the data stores with their
  identity, labels, qualifiers, facts and shared names. No program runs.
- The join of `07e` in the core: each binding name in the code goes to
  the data store of the Worker that runs that code. The 6 binding
  relations of `example-shop` match `03f`.
- Hostile input: the JSON parser has no recursion and a depth limit of
  1 000, a Wrangler file over 10 MB stops the tool with a clear message,
  and a key with no value is refused. 15 examples.
- Spec corrections in `06a`, `06b`, `03d`, `03g`, `10d` and `16d`: the
  own JSON/JSONC parser and its limits, a `script_name` that is not a
  Worker name, the fact of a named environment variant.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
