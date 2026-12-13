---
type: Part
title: "module ikarita-reader-rust::patterns::worker"
description: "The pattern `worker-event` (04d, \"Worker handlers\"): a function with the attribute `#[event(...)]` or `#[worker::event(...)]` whose arguments hold `fetch`, `scheduled` or `queue`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::patterns`](../patterns.md) › module `ikarita-reader-rust::patterns::worker`

# module `ikarita-reader-rust::patterns::worker`

- Kind: module
- Code: [`crates/reader-rust/src/patterns/worker.rs`](../../../../../crates/reader-rust/src/patterns/worker.rs)

## What it does

> The pattern `worker-event` (04d, "Worker handlers"): a function with
> the attribute `#[event(...)]` or `#[worker::event(...)]` whose
> arguments hold `fetch`, `scheduled` or `queue`.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/patterns/worker.rs:8`](../../../../../crates/reader-rust/src/patterns/worker.rs#L8)
- [module `ikarita-reader-rust::patterns::syntax`](syntax.md) · approximate · `use` line · [`crates/reader-rust/src/patterns/worker.rs:10`](../../../../../crates/reader-rust/src/patterns/worker.rs#L10)

Indirect: 1 more part, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__patterns__syntax["module syntax"]
  crate__ikarita_reader_rust__patterns__worker["module worker"]:::this
  crate__ikarita_reader_rust__patterns__worker -.-> crate__ikarita_model
  crate__ikarita_reader_rust__patterns__worker -.-> crate__ikarita_reader_rust__patterns__syntax
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
