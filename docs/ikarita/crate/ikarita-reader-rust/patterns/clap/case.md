---
type: Part
title: "module ikarita-reader-rust::patterns::clap::case"
description: "The name of a clap variant in the case of `rename_all` (04d, step 5): exactly the result of the `heck` crate 0.5, as `clap_derive` uses it."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-rust`](../../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::patterns`](../../patterns.md) › [module `ikarita-reader-rust::patterns::clap`](../clap.md) › module `ikarita-reader-rust::patterns::clap::case`

# module `ikarita-reader-rust::patterns::clap::case`

- Kind: module
- Code: [`crates/reader-rust/src/patterns/clap/case.rs`](../../../../../../crates/reader-rust/src/patterns/clap/case.rs)

## What it does

> The name of a clap variant in the case of `rename_all` (04d, step 5):
> exactly the result of the `heck` crate 0.5, as `clap_derive` uses it.
> The value of `rename_all` is read as clap reads it: its upper camel
> case, in lowercase.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `ikarita-reader-rust::patterns::clap::walk`](walk.md) · approximate · `use` line · [`crates/reader-rust/src/patterns/clap/walk.rs:9`](../../../../../../crates/reader-rust/src/patterns/clap/walk.rs#L9)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__patterns__clap__case["module case"]:::this
  crate__ikarita_reader_rust__patterns__clap__walk["module walk"]
  crate__ikarita_reader_rust__patterns__clap__walk -.-> crate__ikarita_reader_rust__patterns__clap__case
  classDef this stroke-width:3px
```
