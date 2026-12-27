---
type: Part
title: "module ikarita-core::request::inside::files"
description: "Knows which files are in the open folder and which relations go in and out of it."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::inside`](../inside.md) › module `ikarita-core::request::inside::files`

# module `ikarita-core::request::inside::files`

- Kind: module
- Code: [`crates/core/src/request/inside/files.rs`](../../../../../../crates/core/src/request/inside/files.rs)

## What it does

The description file:

> Knows which files are in the open folder and which relations go in and out of it.

Written by claude-code/claude-opus-5-6 on 2026-12-27, for commit b861aef.

The doc comment:

> The files of an open folder and the relations with an end in it.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/request/inside/files.rs:5`](../../../../../../crates/core/src/request/inside/files.rs#L5)
- [module `ikarita-core::levels`](../../levels.md) · approximate · `use` line · [`crates/core/src/request/inside/files.rs:7`](../../../../../../crates/core/src/request/inside/files.rs#L7)
- [module `ikarita-core::request::changed`](../changed.md) · approximate · `use` line, path in the code · [`crates/core/src/request/inside/files.rs:9`](../../../../../../crates/core/src/request/inside/files.rs#L9)
- [module `ikarita-core::request::folders`](../folders.md) · approximate · `use` line · [`crates/core/src/request/inside/files.rs:10`](../../../../../../crates/core/src/request/inside/files.rs#L10)
- [module `ikarita-core::request::items`](../items.md) · approximate · `use` line · [`crates/core/src/request/inside/files.rs:11`](../../../../../../crates/core/src/request/inside/files.rs#L11)

## Used by

- [module `ikarita-core::request::inside::lines`](lines.md) · approximate · `use` line · [`crates/core/src/request/inside/lines.rs:8`](../../../../../../crates/core/src/request/inside/lines.rs#L8)
- [module `ikarita-core::request::inside::outside`](outside.md) · approximate · `use` line · [`crates/core/src/request/inside/outside.rs:8`](../../../../../../crates/core/src/request/inside/outside.rs#L8)
- [module `ikarita-core::request::inside::rows`](rows.md) · approximate · `use` line · [`crates/core/src/request/inside/rows.rs:6`](../../../../../../crates/core/src/request/inside/rows.rs#L6)
- [module `ikarita-core::request::inside::tables`](tables.md) · approximate · `use` line · [`crates/core/src/request/inside/tables.rs:8`](../../../../../../crates/core/src/request/inside/tables.rs#L8)
- [module `ikarita-core::request::inside::words`](words.md) · approximate · `use` line · [`crates/core/src/request/inside/words.rs:6`](../../../../../../crates/core/src/request/inside/words.rs#L6)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__request__changed["module changed"]:::outside
  crate__ikarita_core__request__folders["module folders"]:::outside
  crate__ikarita_core__request__inside__files["module files"]:::this
  crate__ikarita_core__request__inside__lines["module lines"]
  crate__ikarita_core__request__inside__outside["module outside"]
  crate__ikarita_core__request__inside__rows["module rows"]
  crate__ikarita_core__request__inside__tables["module tables"]
  crate__ikarita_core__request__inside__words["module words"]
  crate__ikarita_core__request__items["module items"]:::outside
  crate__ikarita_core__request__inside__files -.-> crate__ikarita_model
  crate__ikarita_core__request__inside__files -.-> crate__ikarita_core__levels
  crate__ikarita_core__request__inside__files -.-> crate__ikarita_core__request__changed
  crate__ikarita_core__request__inside__files -.-> crate__ikarita_core__request__folders
  crate__ikarita_core__request__inside__files -.-> crate__ikarita_core__request__items
  crate__ikarita_core__request__inside__lines -.-> crate__ikarita_core__request__inside__files
  crate__ikarita_core__request__inside__outside -.-> crate__ikarita_core__request__inside__files
  crate__ikarita_core__request__inside__rows -.-> crate__ikarita_core__request__inside__files
  crate__ikarita_core__request__inside__tables -.-> crate__ikarita_core__request__inside__files
  crate__ikarita_core__request__inside__words -.-> crate__ikarita_core__request__inside__files
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
