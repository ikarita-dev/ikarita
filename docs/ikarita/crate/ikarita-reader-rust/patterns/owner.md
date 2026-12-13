---
type: Part
title: "module ikarita-reader-rust::patterns::owner"
description: "The owner of an entry point or a page (02b, 04d): the deepest part that contains the code at its place."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::patterns`](../patterns.md) › module `ikarita-reader-rust::patterns::owner`

# module `ikarita-reader-rust::patterns::owner`

- Kind: module
- Code: [`crates/reader-rust/src/patterns/owner.rs`](../../../../../crates/reader-rust/src/patterns/owner.rs)

## What it does

> The owner of an entry point or a page (02b, 04d): the deepest part that
> contains the code at its place. That is a module written inside a file
> whose span holds the line, else the module whose file it is, else the
> crate. The spans of one file nest or do not meet, so one sweep over
> the sorted lines finds each owner: the work grows with the number of
> places and parts, times a logarithm.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/reader-rust/src/patterns/owner.rs:10`](../../../../../crates/reader-rust/src/patterns/owner.rs#L10)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__patterns__owner["module owner"]:::this
  crate__ikarita_reader_rust__patterns__owner -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
