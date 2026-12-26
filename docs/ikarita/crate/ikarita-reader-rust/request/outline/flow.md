---
type: Part
title: "module ikarita-reader-rust::request::outline::flow"
description: "The expressions of a function that choose, repeat or end (33d)."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-rust`](../../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::request`](../../request.md) › [module `ikarita-reader-rust::request::outline`](../outline.md) › module `ikarita-reader-rust::request::outline::flow`

# module `ikarita-reader-rust::request::outline::flow`

- Kind: module
- Code: [`crates/reader-rust/src/request/outline/flow.rs`](../../../../../../crates/reader-rust/src/request/outline/flow.rs)

## What it does

> The expressions of a function that choose, repeat or end (33d).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-rust::request::outline::around`](around.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/flow.rs:6`](../../../../../../crates/reader-rust/src/request/outline/flow.rs#L6)
- [module `ikarita-reader-rust::request::outline::body`](body.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/flow.rs:7`](../../../../../../crates/reader-rust/src/request/outline/flow.rs#L7)
- [module `ikarita-reader-rust::request::outline::text`](text.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/flow.rs:8`](../../../../../../crates/reader-rust/src/request/outline/flow.rs#L8)
- [module `ikarita-reader-rust::source`](../../source.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/flow.rs:9`](../../../../../../crates/reader-rust/src/request/outline/flow.rs#L9)

Indirect: 6 more parts, through the parts above.

## Used by

- [module `ikarita-reader-rust::request::outline::body`](body.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/body.rs:11`](../../../../../../crates/reader-rust/src/request/outline/body.rs#L11)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__request__outline__around["module around"]
  crate__ikarita_reader_rust__request__outline__body["module body"]
  crate__ikarita_reader_rust__request__outline__flow["module flow"]:::this
  crate__ikarita_reader_rust__request__outline__text["module text"]
  crate__ikarita_reader_rust__source["module source"]:::outside
  crate__ikarita_reader_rust__request__outline__body -.-> crate__ikarita_reader_rust__request__outline__flow
  crate__ikarita_reader_rust__request__outline__flow -.-> crate__ikarita_reader_rust__request__outline__around
  crate__ikarita_reader_rust__request__outline__flow -.-> crate__ikarita_reader_rust__request__outline__body
  crate__ikarita_reader_rust__request__outline__flow -.-> crate__ikarita_reader_rust__request__outline__text
  crate__ikarita_reader_rust__request__outline__flow -.-> crate__ikarita_reader_rust__source
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
