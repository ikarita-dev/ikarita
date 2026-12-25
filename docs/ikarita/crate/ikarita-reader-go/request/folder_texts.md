---
type: Part
title: "module ikarita-reader-go::request::folder_texts"
description: "The texts of the served folders that one file alone does not say (33e, D869): the constants of the other files and packages come from the outlines."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-go`](../../ikarita-reader-go.md) › [module `ikarita-reader-go::request`](../request.md) › module `ikarita-reader-go::request::folder_texts`

# module `ikarita-reader-go::request::folder_texts`

- Kind: module
- Code: [`crates/reader-go/src/request/folder_texts.rs`](../../../../../crates/reader-go/src/request/folder_texts.rs)

## What it does

> The texts of the served folders that one file alone does not say (33e,
> D869): the constants of the other files and packages come from the
> outlines.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-go::package`](../package.md) · approximate · `use` line · [`crates/reader-go/src/request/folder_texts.rs:10`](../../../../../crates/reader-go/src/request/folder_texts.rs#L10)
- [module `ikarita-reader-go::request::index`](~69ndex.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/folder_texts.rs:7`](../../../../../crates/reader-go/src/request/folder_texts.rs#L7)
- [module `ikarita-reader-go::request::outline`](outline.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/folder_texts.rs:8`](../../../../../crates/reader-go/src/request/folder_texts.rs#L8)
- [module `ikarita-reader-go::request::values`](values.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/folder_texts.rs:9`](../../../../../crates/reader-go/src/request/folder_texts.rs#L9)

Indirect: 4 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__package["module package"]:::outside
  crate__ikarita_reader_go__request__folder_Utexts["module folder_texts"]:::this
  crate__ikarita_reader_go__request___T69ndex["module index"]
  crate__ikarita_reader_go__request__outline["module outline"]
  crate__ikarita_reader_go__request__values["module values"]
  crate__ikarita_reader_go__request__folder_Utexts -.-> crate__ikarita_reader_go__package
  crate__ikarita_reader_go__request__folder_Utexts -.-> crate__ikarita_reader_go__request___T69ndex
  crate__ikarita_reader_go__request__folder_Utexts -.-> crate__ikarita_reader_go__request__outline
  crate__ikarita_reader_go__request__folder_Utexts -.-> crate__ikarita_reader_go__request__values
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
