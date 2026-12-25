---
type: Part
title: "module ikarita-reader-go::request::outline::calls"
description: "The calls of a function body."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-go`](../../../ikarita-reader-go.md) › [module `ikarita-reader-go::request`](../../request.md) › [module `ikarita-reader-go::request::outline`](../outline.md) › module `ikarita-reader-go::request::outline::calls`

# module `ikarita-reader-go::request::outline::calls`

- Kind: module
- Code: [`crates/reader-go/src/request/outline/calls.rs`](../../../../../../crates/reader-go/src/request/outline/calls.rs)

## What it does

> The calls of a function body.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-go::patterns`](../../patterns.md) · approximate · `use` line · [`crates/reader-go/src/request/outline/calls.rs:7`](../../../../../../crates/reader-go/src/request/outline/calls.rs#L7)
- [module `ikarita-reader-go::request::outline::body`](body.md) · approximate · `use` line · [`crates/reader-go/src/request/outline/calls.rs:5`](../../../../../../crates/reader-go/src/request/outline/calls.rs#L5)

Indirect: 3 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__patterns["module patterns"]:::outside
  crate__ikarita_reader_go__request__outline__body["module body"]
  crate__ikarita_reader_go__request__outline__calls["module calls"]:::this
  crate__ikarita_reader_go__request__outline__calls -.-> crate__ikarita_reader_go__patterns
  crate__ikarita_reader_go__request__outline__calls -.-> crate__ikarita_reader_go__request__outline__body
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
