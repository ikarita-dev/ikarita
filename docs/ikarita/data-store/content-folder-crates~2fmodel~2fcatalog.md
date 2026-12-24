---
type: Part
title: "content folder crates/model/catalog"
description: "Content folder: files `3 .txt`."
x-ikarita-format: "1"
---

[Map](../README.md) › content folder `crates/model/catalog`

# content folder `crates/model/catalog`

- Kind: content folder
- Code: [`crates/model/catalog/`](../../../crates/model/catalog/)

## Used for

`ikarita-model ›`

- [module `ikarita-model::catalog`](../crate/ikarita-model/catalog.md): The catalog of known packages (21b, D273 to D275): the one table that maps a package of npm, crates.io or Go modules, or the host of an address (22b, D303), to an outside service or a database engine. Reads `crates/model/catalog`.

## What it does

- Files: `3 .txt`

## Uses

None.

## Used by

- [crate `ikarita-model`](../crate/ikarita-model.md) · approximate · reads `crates/model/catalog`, 1 relation of a part inside · [`crates/model/src/catalog.rs:14`](../../../crates/model/src/catalog.rs#L14)

Indirect: 16 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_crates_T2fmodel_T2fcatalog[("content folder crates/model/catalog")]:::this
  crate__ikarita_model("crate ikarita-model · library")
  crate__ikarita_model -.-> data_store__content_folder_crates_T2fmodel_T2fcatalog
  classDef this stroke-width:3px
```
