---
type: Part
title: "module ikarita-reader-rust::request::words"
description: "The names of Rust, axum and the common libraries that say how a value passes (33d, \"How a call is followed\")."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::request`](../request.md) › module `ikarita-reader-rust::request::words`

# module `ikarita-reader-rust::request::words`

- Kind: module
- Code: [`crates/reader-rust/src/request/words.rs`](../../../../../crates/reader-rust/src/request/words.rs)

## What it does

> The names of Rust, axum and the common libraries that say how a value
> passes (33d, "How a call is followed"). None of them is a name of an
> app.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-rust::request::follow`](follow.md) · approximate · 3 relations of parts inside · [`crates/reader-rust/src/request/follow/routers/answers.rs:8`](../../../../../crates/reader-rust/src/request/follow/routers/answers.rs#L8)
- [module `ikarita-reader-rust::request::outline`](outline.md) · approximate · 2 relations of parts inside · [`crates/reader-rust/src/request/outline/body.rs:12`](../../../../../crates/reader-rust/src/request/outline/body.rs#L12)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__request__follow["module follow"]
  crate__ikarita_reader_rust__request__outline["module outline"]
  crate__ikarita_reader_rust__request__words["module words"]:::this
  crate__ikarita_reader_rust__request__follow -.-> crate__ikarita_reader_rust__request__words
  crate__ikarita_reader_rust__request__outline -.-> crate__ikarita_reader_rust__request__words
  classDef this stroke-width:3px
```
