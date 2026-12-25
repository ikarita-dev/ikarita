---
type: Part
title: "module ikarita-reader-rust::request::follow::routers::answers"
description: "The handler of each method of a route: `get(list).post(books::add)`, `on(MethodFilter::GET, list)`, a closure, or a function that gives the method router."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita-reader-rust`](../../../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::request`](../../../request.md) › [module `ikarita-reader-rust::request::follow`](../../follow.md) › [module `ikarita-reader-rust::request::follow::routers`](../routers.md) › module `ikarita-reader-rust::request::follow::routers::answers`

# module `ikarita-reader-rust::request::follow::routers::answers`

- Kind: module
- Code: [`crates/reader-rust/src/request/follow/routers/answers.rs`](../../../../../../../crates/reader-rust/src/request/follow/routers/answers.rs)

## What it does

> The handler of each method of a route: `get(list).post(books::add)`,
> `on(MethodFilter::GET, list)`, a closure, or a function that gives the
> method router.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-rust::request::follow::values`](../values.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/request/follow/routers/answers.rs:6`](../../../../../../../crates/reader-rust/src/request/follow/routers/answers.rs#L6)
- [module `ikarita-reader-rust::request::outline`](../../outline.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/request/follow/routers/answers.rs:7`](../../../../../../../crates/reader-rust/src/request/follow/routers/answers.rs#L7)
- [module `ikarita-reader-rust::request::words`](../../words.md) · approximate · `use` line · [`crates/reader-rust/src/request/follow/routers/answers.rs:8`](../../../../../../../crates/reader-rust/src/request/follow/routers/answers.rs#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__request__follow__routers__answers["module answers"]:::this
  crate__ikarita_reader_rust__request__follow__values["module values"]:::outside
  crate__ikarita_reader_rust__request__outline["module outline"]:::outside
  crate__ikarita_reader_rust__request__words["module words"]:::outside
  crate__ikarita_reader_rust__request__follow__routers__answers -.-> crate__ikarita_reader_rust__request__follow__values
  crate__ikarita_reader_rust__request__follow__routers__answers -.-> crate__ikarita_reader_rust__request__outline
  crate__ikarita_reader_rust__request__follow__routers__answers -.-> crate__ikarita_reader_rust__request__words
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
