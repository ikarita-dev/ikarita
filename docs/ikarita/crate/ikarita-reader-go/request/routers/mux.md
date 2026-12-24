---
type: Part
title: "module ikarita-reader-go::request::routers::mux"
description: "The routes of gorilla/mux: a chain of calls on one route."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-go`](../../../ikarita-reader-go.md) › [module `ikarita-reader-go::request`](../../request.md) › [module `ikarita-reader-go::request::routers`](../routers.md) › module `ikarita-reader-go::request::routers::mux`

# module `ikarita-reader-go::request::routers::mux`

- Kind: module
- Code: [`crates/reader-go/src/request/routers/mux.rs`](../../../../../../crates/reader-go/src/request/routers/mux.rs)

## What it does

> The routes of gorilla/mux: a chain of calls on one route.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-go::request::outline`](../outline.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/routers/mux.rs:7`](../../../../../../crates/reader-go/src/request/routers/mux.rs#L7)
- [module `ikarita-reader-go::request::routers::rows`](rows.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/routers/mux.rs:5`](../../../../../../crates/reader-go/src/request/routers/mux.rs#L5)
- [module `ikarita-reader-go::request::values`](../values.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/routers/mux.rs:8`](../../../../../../crates/reader-go/src/request/routers/mux.rs#L8)
- [module `ikarita-reader-go::request::words`](../words.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/routers/mux.rs:9`](../../../../../../crates/reader-go/src/request/routers/mux.rs#L9)

Indirect: 3 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__request__outline["module outline"]:::outside
  crate__ikarita_reader_go__request__routers__mux["module mux"]:::this
  crate__ikarita_reader_go__request__routers__rows["module rows"]
  crate__ikarita_reader_go__request__values["module values"]:::outside
  crate__ikarita_reader_go__request__words["module words"]:::outside
  crate__ikarita_reader_go__request__routers__mux -.-> crate__ikarita_reader_go__request__outline
  crate__ikarita_reader_go__request__routers__mux -.-> crate__ikarita_reader_go__request__routers__rows
  crate__ikarita_reader_go__request__routers__mux -.-> crate__ikarita_reader_go__request__values
  crate__ikarita_reader_go__request__routers__mux -.-> crate__ikarita_reader_go__request__words
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
