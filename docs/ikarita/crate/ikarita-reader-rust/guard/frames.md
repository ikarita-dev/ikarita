---
type: Part
title: "module ikarita-reader-rust::guard::frames"
description: "The levels and the count of the guard (see the guard)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::guard`](../guard.md) › module `ikarita-reader-rust::guard::frames`

# module `ikarita-reader-rust::guard::frames`

- Kind: module
- Code: [`crates/reader-rust/src/guard/frames.rs`](../../../../../crates/reader-rust/src/guard/frames.rs)

## What it does

> The levels and the count of the guard (see the guard).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-rust::guard::items`](items.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/guard/frames.rs:9`](../../../../../crates/reader-rust/src/guard/frames.rs#L9)

## Used by

- [module `ikarita-reader-rust::guard::items`](items.md) · approximate · `use` line · [`crates/reader-rust/src/guard/items.rs:21`](../../../../../crates/reader-rust/src/guard/items.rs#L21)
- [module `ikarita-reader-rust::guard::punct`](punct.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/guard/punct.rs:5`](../../../../../crates/reader-rust/src/guard/punct.rs#L5)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__guard__frames["module frames"]:::this
  crate__ikarita_reader_rust__guard__items["module items"]
  crate__ikarita_reader_rust__guard__punct["module punct"]
  crate__ikarita_reader_rust__guard__frames -.-> crate__ikarita_reader_rust__guard__items
  crate__ikarita_reader_rust__guard__items -.-> crate__ikarita_reader_rust__guard__frames
  crate__ikarita_reader_rust__guard__punct -.-> crate__ikarita_reader_rust__guard__frames
  classDef this stroke-width:3px
```
