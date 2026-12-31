---
type: Part
title: "module ikarita-reader-go::request::routers::own"
description: "A router type that the App makes itself around the router of a library (33e, \"The limits\"): the reader sees its routes and does not read them."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-go`](../../../ikarita-reader-go.md) › [module `ikarita-reader-go::request`](../../request.md) › [module `ikarita-reader-go::request::routers`](../routers.md) › module `ikarita-reader-go::request::routers::own`

# module `ikarita-reader-go::request::routers::own`

- Kind: module
- Code: [`crates/reader-go/src/request/routers/own.rs`](../../../../../../crates/reader-go/src/request/routers/own.rs)

## What it does

> A router type that the App makes itself around the router of a library
> (33e, "The limits"): the reader sees its routes and does not read them.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-go::request::index`](../~69ndex.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/routers/own.rs:5`](../../../../../../crates/reader-go/src/request/routers/own.rs#L5)
- [module `ikarita-reader-go::request::outline`](../outline.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/routers/own.rs:6`](../../../../../../crates/reader-go/src/request/routers/own.rs#L6)
- [module `ikarita-reader-go::request::texts`](../texts.md) · approximate · `use` line · [`crates/reader-go/src/request/routers/own.rs:7`](../../../../../../crates/reader-go/src/request/routers/own.rs#L7)
- [module `ikarita-reader-go::request::words`](../words.md) · approximate · `use` line · [`crates/reader-go/src/request/routers/own.rs:8`](../../../../../../crates/reader-go/src/request/routers/own.rs#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__request___T69ndex["module index"]:::outside
  crate__ikarita_reader_go__request__outline["module outline"]:::outside
  crate__ikarita_reader_go__request__routers__own["module own"]:::this
  crate__ikarita_reader_go__request__texts["module texts"]:::outside
  crate__ikarita_reader_go__request__words["module words"]:::outside
  crate__ikarita_reader_go__request__routers__own -.-> crate__ikarita_reader_go__request___T69ndex
  crate__ikarita_reader_go__request__routers__own -.-> crate__ikarita_reader_go__request__outline
  crate__ikarita_reader_go__request__routers__own -.-> crate__ikarita_reader_go__request__texts
  crate__ikarita_reader_go__request__routers__own -.-> crate__ikarita_reader_go__request__words
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
