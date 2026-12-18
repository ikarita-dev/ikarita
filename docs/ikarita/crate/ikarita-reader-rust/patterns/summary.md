---
type: Part
title: "module ikarita-reader-rust::patterns::summary"
description: "What a pattern takes from one file (04b, \"The memory of the reader\"; 04d): a small summary that the reader takes while it holds the syntax tree of the file for the walk."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::patterns`](../patterns.md) › module `ikarita-reader-rust::patterns::summary`

# module `ikarita-reader-rust::patterns::summary`

- Kind: module
- Code: [`crates/reader-rust/src/patterns/summary.rs`](../../../../../crates/reader-rust/src/patterns/summary.rs)

## What it does

> What a pattern takes from one file (04b, "The memory of the reader";
> 04d): a small summary that the reader takes while it holds the syntax
> tree of the file for the walk. The pattern then finds its items from
> the summaries of the files in the order of the unit, with the budget
> of the crate, and gets the same result as from the trees.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/patterns/summary.rs:7`](../../../../../crates/reader-rust/src/patterns/summary.rs#L7)
- [module `ikarita-reader-rust::code`](../code.md) · approximate · `use` line · [`crates/reader-rust/src/patterns/summary.rs:10`](../../../../../crates/reader-rust/src/patterns/summary.rs#L10)
- [module `ikarita-reader-rust::patterns::clap`](clap.md) · approximate · `use` line · [`crates/reader-rust/src/patterns/summary.rs:9`](../../../../../crates/reader-rust/src/patterns/summary.rs#L9)

Indirect: 3 more parts, through the parts above.

## Used by

- [module `ikarita-reader-rust::patterns::worker_router`](worker_router.md) · approximate · `use` line · [`crates/reader-rust/src/patterns/worker_router.rs:14`](../../../../../crates/reader-rust/src/patterns/worker_router.rs#L14)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__code["module code"]:::outside
  crate__ikarita_reader_rust__patterns__clap["module clap"]
  crate__ikarita_reader_rust__patterns__summary["module summary"]:::this
  crate__ikarita_reader_rust__patterns__worker_Urouter["module worker_router"]
  crate__ikarita_reader_rust__patterns__summary -.-> crate__ikarita_model
  crate__ikarita_reader_rust__patterns__summary -.-> crate__ikarita_reader_rust__code
  crate__ikarita_reader_rust__patterns__summary -.-> crate__ikarita_reader_rust__patterns__clap
  crate__ikarita_reader_rust__patterns__worker_Urouter -.-> crate__ikarita_reader_rust__patterns__summary
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
