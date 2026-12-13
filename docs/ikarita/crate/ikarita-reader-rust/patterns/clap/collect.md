---
type: Part
title: "module ikarita-reader-rust::patterns::clap::collect"
description: "What the pattern `clap-command` reads in a crate (04d, \"clap derive commands\"): each struct and each enum, with the attributes `#[command(...)]` and `#[clap(...)]` read in the same way."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-rust`](../../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::patterns`](../../patterns.md) › [module `ikarita-reader-rust::patterns::clap`](../clap.md) › module `ikarita-reader-rust::patterns::clap::collect`

# module `ikarita-reader-rust::patterns::clap::collect`

- Kind: module
- Code: [`crates/reader-rust/src/patterns/clap/collect.rs`](../../../../../../crates/reader-rust/src/patterns/clap/collect.rs)

## What it does

> What the pattern `clap-command` reads in a crate (04d, "clap derive
> commands"): each struct and each enum, with the attributes
> `#[command(...)]` and `#[clap(...)]` read in the same way.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-rust::patterns::clap::fields`](fields.md) · approximate · `use` line · [`crates/reader-rust/src/patterns/clap/collect.rs:11`](../../../../../../crates/reader-rust/src/patterns/clap/collect.rs#L11)
- [module `ikarita-reader-rust::patterns::syntax`](../syntax.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/patterns/clap/collect.rs:15`](../../../../../../crates/reader-rust/src/patterns/clap/collect.rs#L15)
- [module `ikarita-reader-rust::source`](../../source.md) · approximate · `use` line · [`crates/reader-rust/src/patterns/clap/collect.rs:17`](../../../../../../crates/reader-rust/src/patterns/clap/collect.rs#L17)

## Used by

- [module `ikarita-reader-rust::patterns::clap::fields`](fields.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/patterns/clap/fields.rs:8`](../../../../../../crates/reader-rust/src/patterns/clap/fields.rs#L8)
- [module `ikarita-reader-rust::patterns::clap::walk`](walk.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/patterns/clap/walk.rs:10`](../../../../../../crates/reader-rust/src/patterns/clap/walk.rs#L10)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__patterns__clap__collect["module collect"]:::this
  crate__ikarita_reader_rust__patterns__clap__fields["module fields"]
  crate__ikarita_reader_rust__patterns__clap__walk["module walk"]
  crate__ikarita_reader_rust__patterns__syntax["module syntax"]:::outside
  crate__ikarita_reader_rust__source["module source"]:::outside
  crate__ikarita_reader_rust__patterns__clap__collect -.-> crate__ikarita_reader_rust__patterns__clap__fields
  crate__ikarita_reader_rust__patterns__clap__collect -.-> crate__ikarita_reader_rust__patterns__syntax
  crate__ikarita_reader_rust__patterns__clap__collect -.-> crate__ikarita_reader_rust__source
  crate__ikarita_reader_rust__patterns__clap__fields -.-> crate__ikarita_reader_rust__patterns__clap__collect
  crate__ikarita_reader_rust__patterns__clap__walk -.-> crate__ikarita_reader_rust__patterns__clap__collect
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
