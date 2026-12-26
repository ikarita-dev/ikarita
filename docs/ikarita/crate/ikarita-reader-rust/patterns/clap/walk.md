---
type: Part
title: "module ikarita-reader-rust::patterns::clap::walk"
description: "The walk of the pattern `clap-command` (04d, steps 4 to 8): from each root down its subcommand enums, with a stack of its own."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-rust`](../../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::patterns`](../../patterns.md) › [module `ikarita-reader-rust::patterns::clap`](../clap.md) › module `ikarita-reader-rust::patterns::clap::walk`

# module `ikarita-reader-rust::patterns::clap::walk`

- Kind: module
- Code: [`crates/reader-rust/src/patterns/clap/walk.rs`](../../../../../../crates/reader-rust/src/patterns/clap/walk.rs)

## What it does

> The walk of the pattern `clap-command` (04d, steps 4 to 8): from each
> root down its subcommand enums, with a stack of its own. A label is
> made only when its command is walked, inside the budget.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/patterns/clap/walk.rs:7`](../../../../../../crates/reader-rust/src/patterns/clap/walk.rs#L7)
- [module `ikarita-reader-rust::patterns::clap::case`](case.md) · approximate · `use` line · [`crates/reader-rust/src/patterns/clap/walk.rs:9`](../../../../../../crates/reader-rust/src/patterns/clap/walk.rs#L9)
- [module `ikarita-reader-rust::patterns::clap::collect`](collect.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/patterns/clap/walk.rs:10`](../../../../../../crates/reader-rust/src/patterns/clap/walk.rs#L10)

Indirect: 3 more parts, through the parts above.

## Used by

- [module `ikarita-reader-rust::entries`](../../entries.md) · approximate · path in the code · [`crates/reader-rust/src/entries.rs:103`](../../../../../../crates/reader-rust/src/entries.rs#L103)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__entries["module entries"]:::outside
  crate__ikarita_reader_rust__patterns__clap__case["module case"]
  crate__ikarita_reader_rust__patterns__clap__collect["module collect"]
  crate__ikarita_reader_rust__patterns__clap__walk["module walk"]:::this
  crate__ikarita_reader_rust__entries -.-> crate__ikarita_reader_rust__patterns__clap__walk
  crate__ikarita_reader_rust__patterns__clap__walk -.-> crate__ikarita_model
  crate__ikarita_reader_rust__patterns__clap__walk -.-> crate__ikarita_reader_rust__patterns__clap__case
  crate__ikarita_reader_rust__patterns__clap__walk -.-> crate__ikarita_reader_rust__patterns__clap__collect
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
