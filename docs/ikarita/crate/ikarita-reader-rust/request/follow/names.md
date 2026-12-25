---
type: Part
title: "module ikarita-reader-rust::request::follow::names"
description: "What a path of the code names (33d, \"How a call is followed\"): a module, a type, a function or a constant, through the `use` items, the re-exports, the glob imports and the libraries of the repository."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-rust`](../../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::request`](../../request.md) › [module `ikarita-reader-rust::request::follow`](../follow.md) › module `ikarita-reader-rust::request::follow::names`

# module `ikarita-reader-rust::request::follow::names`

- Kind: module
- Code: [`crates/reader-rust/src/request/follow/names.rs`](../../../../../../crates/reader-rust/src/request/follow/names.rs)

## What it does

> What a path of the code names (33d, "How a call is followed"): a
> module, a type, a function or a constant, through the `use` items, the
> re-exports, the glob imports and the libraries of the repository. A
> module and a function can have the same name: the space says which one
> the code needs.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-rust::module_ids`](../../module_ids.md) · approximate · path in the code · [`crates/reader-rust/src/request/follow/names.rs:88`](../../../../../../crates/reader-rust/src/request/follow/names.rs#L88)
- [module `ikarita-reader-rust::request::follow::index`](~69ndex.md) · approximate · `use` line · [`crates/reader-rust/src/request/follow/names.rs:7`](../../../../../../crates/reader-rust/src/request/follow/names.rs#L7)

Indirect: 4 more parts, through the parts above.

## Used by

- [module `ikarita-reader-rust::request::follow::index`](~69ndex.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/request/follow/index.rs:8`](../../../../../../crates/reader-rust/src/request/follow/index.rs#L8)
- [module `ikarita-reader-rust::request::follow::values`](values.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-rust/src/request/follow/values.rs:12`](../../../../../../crates/reader-rust/src/request/follow/values.rs#L12)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__module_Uids["module module_ids"]:::outside
  crate__ikarita_reader_rust__request__follow___T69ndex["module index"]
  crate__ikarita_reader_rust__request__follow__names["module names"]:::this
  crate__ikarita_reader_rust__request__follow__values["module values"]
  crate__ikarita_reader_rust__request__follow___T69ndex -.-> crate__ikarita_reader_rust__request__follow__names
  crate__ikarita_reader_rust__request__follow__names -.-> crate__ikarita_reader_rust__module_Uids
  crate__ikarita_reader_rust__request__follow__names -.-> crate__ikarita_reader_rust__request__follow___T69ndex
  crate__ikarita_reader_rust__request__follow__values -.-> crate__ikarita_reader_rust__request__follow__names
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
