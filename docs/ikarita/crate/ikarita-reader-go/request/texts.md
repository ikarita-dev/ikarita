---
type: Part
title: "module ikarita-reader-go::request::texts"
description: "The fixed texts of the code: a string, a constant, a sum, `Sprintf` and `path.Join`, with a hole for each part that only the running program knows."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-go`](../../ikarita-reader-go.md) › [module `ikarita-reader-go::request`](../request.md) › module `ikarita-reader-go::request::texts`

# module `ikarita-reader-go::request::texts`

- Kind: module
- Code: [`crates/reader-go/src/request/texts.rs`](../../../../../crates/reader-go/src/request/texts.rs)

## What it does

> The fixed texts of the code: a string, a constant, a sum, `Sprintf` and
> `path.Join`, with a hole for each part that only the running program
> knows.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/reader-go/src/request/texts.rs:7`](../../../../../crates/reader-go/src/request/texts.rs#L7)
- [module `ikarita-reader-go::request::index`](~69ndex.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/texts.rs:9`](../../../../../crates/reader-go/src/request/texts.rs#L9)
- [module `ikarita-reader-go::request::outline`](outline.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/texts.rs:10`](../../../../../crates/reader-go/src/request/texts.rs#L10)
- [module `ikarita-reader-go::request::values`](values.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/texts.rs:11`](../../../../../crates/reader-go/src/request/texts.rs#L11)

Indirect: 4 more parts, through the parts above.

## Used by

- [module `ikarita-reader-go::entries`](../entries.md) · approximate · path in the code · [`crates/reader-go/src/entries.rs:157`](../../../../../crates/reader-go/src/entries.rs#L157)
- [module `ikarita-reader-go::request::gorm`](gorm.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-go/src/request/gorm.rs:10`](../../../../../crates/reader-go/src/request/gorm.rs#L10)
- [module `ikarita-reader-go::request::routers`](routers.md) · approximate · 2 relations of parts inside · [`crates/reader-go/src/request/routers/node.rs:6`](../../../../../crates/reader-go/src/request/routers/node.rs#L6)
- [module `ikarita-reader-go::request::templates`](templates.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-go/src/request/templates.rs:11`](../../../../../crates/reader-go/src/request/templates.rs#L11)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_go__entries["module entries"]:::outside
  crate__ikarita_reader_go__request__gorm["module gorm"]
  crate__ikarita_reader_go__request___T69ndex["module index"]
  crate__ikarita_reader_go__request__outline["module outline"]
  crate__ikarita_reader_go__request__routers["module routers"]
  crate__ikarita_reader_go__request__templates["module templates"]
  crate__ikarita_reader_go__request__texts["module texts"]:::this
  crate__ikarita_reader_go__request__values["module values"]
  crate__ikarita_reader_go__entries -.-> crate__ikarita_reader_go__request__texts
  crate__ikarita_reader_go__request__gorm -.-> crate__ikarita_reader_go__request__texts
  crate__ikarita_reader_go__request__routers -.-> crate__ikarita_reader_go__request__texts
  crate__ikarita_reader_go__request__templates -.-> crate__ikarita_reader_go__request__texts
  crate__ikarita_reader_go__request__texts -.-> crate__ikarita_model
  crate__ikarita_reader_go__request__texts -.-> crate__ikarita_reader_go__request___T69ndex
  crate__ikarita_reader_go__request__texts -.-> crate__ikarita_reader_go__request__outline
  crate__ikarita_reader_go__request__texts -.-> crate__ikarita_reader_go__request__values
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
