---
type: Part
title: "module ikarita-reader-go::request::routers::paths"
description: "The labels of the routes: each path with the prefixes of the routers around it."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-go`](../../../ikarita-reader-go.md) › [module `ikarita-reader-go::request`](../../request.md) › [module `ikarita-reader-go::request::routers`](../routers.md) › module `ikarita-reader-go::request::routers::paths`

# module `ikarita-reader-go::request::routers::paths`

- Kind: module
- Code: [`crates/reader-go/src/request/routers/paths.rs`](../../../../../../crates/reader-go/src/request/routers/paths.rs)

## What it does

> The labels of the routes: each path with the prefixes of the routers
> around it.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/routers/paths.rs:6`](../../../../../../crates/reader-go/src/request/routers/paths.rs#L6)
- [module `ikarita-reader-go::request::words`](../words.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/routers/paths.rs:9`](../../../../../../crates/reader-go/src/request/routers/paths.rs#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_go__request__routers__paths["module paths"]:::this
  crate__ikarita_reader_go__request__words["module words"]:::outside
  crate__ikarita_reader_go__request__routers__paths -.-> crate__ikarita_model
  crate__ikarita_reader_go__request__routers__paths -.-> crate__ikarita_reader_go__request__words
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
