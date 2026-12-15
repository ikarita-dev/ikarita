---
type: Part
title: "module ikarita-reader-rust::candidates"
description: "The candidates (04a, step 1 of \"How the reader finds its files\"): each `Cargo.toml` outside a skipped path and outside a folder `tests`, `examples` or `benches`, sorted by the number of `/`, then in byte order."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) › module `ikarita-reader-rust::candidates`

# module `ikarita-reader-rust::candidates`

- Kind: module
- Code: [`crates/reader-rust/src/candidates.rs`](../../../../crates/reader-rust/src/candidates.rs)

## What it does

> The candidates (04a, step 1 of "How the reader finds its files"): each
> `Cargo.toml` outside a skipped path and outside a folder `tests`,
> `examples` or `benches`, sorted by the number of `/`, then in byte
> order.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `ikarita-reader-rust::parts`](parts.md) · approximate · `use` line · [`crates/reader-rust/src/parts.rs:8`](../../../../crates/reader-rust/src/parts.rs#L8)

Indirect: 13 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__candidates["module candidates"]:::this
  crate__ikarita_reader_rust__parts["module parts"]
  crate__ikarita_reader_rust__parts -.-> crate__ikarita_reader_rust__candidates
  classDef this stroke-width:3px
```
