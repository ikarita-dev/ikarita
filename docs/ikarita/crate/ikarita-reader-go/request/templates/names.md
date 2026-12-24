---
type: Part
title: "module ikarita-reader-go::request::templates::names"
description: "The names of the templates that a call gives to `html/template`, Gin and Echo."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-go`](../../../ikarita-reader-go.md) › [module `ikarita-reader-go::request`](../../request.md) › [module `ikarita-reader-go::request::templates`](../templates.md) › module `ikarita-reader-go::request::templates::names`

# module `ikarita-reader-go::request::templates::names`

- Kind: module
- Code: [`crates/reader-go/src/request/templates/names.rs`](../../../../../../crates/reader-go/src/request/templates/names.rs)

## What it does

> The names of the templates that a call gives to `html/template`, Gin and
> Echo.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-go::request::index`](../~69ndex.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/templates/names.rs:6`](../../../../../../crates/reader-go/src/request/templates/names.rs#L6)
- [module `ikarita-reader-go::request::outline`](../outline.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/templates/names.rs:7`](../../../../../../crates/reader-go/src/request/templates/names.rs#L7)
- [module `ikarita-reader-go::request::texts`](../texts.md) · approximate · `use` line · [`crates/reader-go/src/request/templates/names.rs:8`](../../../../../../crates/reader-go/src/request/templates/names.rs#L8)
- [module `ikarita-reader-go::request::values`](../values.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/templates/names.rs:9`](../../../../../../crates/reader-go/src/request/templates/names.rs#L9)
- [module `ikarita-reader-go::request::words`](../words.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/templates/names.rs:10`](../../../../../../crates/reader-go/src/request/templates/names.rs#L10)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__request___T69ndex["module index"]:::outside
  crate__ikarita_reader_go__request__outline["module outline"]:::outside
  crate__ikarita_reader_go__request__templates__names["module names"]:::this
  crate__ikarita_reader_go__request__texts["module texts"]:::outside
  crate__ikarita_reader_go__request__values["module values"]:::outside
  crate__ikarita_reader_go__request__words["module words"]:::outside
  crate__ikarita_reader_go__request__templates__names -.-> crate__ikarita_reader_go__request___T69ndex
  crate__ikarita_reader_go__request__templates__names -.-> crate__ikarita_reader_go__request__outline
  crate__ikarita_reader_go__request__templates__names -.-> crate__ikarita_reader_go__request__texts
  crate__ikarita_reader_go__request__templates__names -.-> crate__ikarita_reader_go__request__values
  crate__ikarita_reader_go__request__templates__names -.-> crate__ikarita_reader_go__request__words
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
