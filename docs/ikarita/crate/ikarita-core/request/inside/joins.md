---
type: Part
title: "module ikarita-core::request::inside::joins"
description: "The lines of an open folder that become one line to or from the folder (33i): the ones of a box that uses many rows, or that many rows use, and the ones of a file with the routes of many files."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::inside`](../inside.md) › module `ikarita-core::request::inside::joins`

# module `ikarita-core::request::inside::joins`

- Kind: module
- Code: [`crates/core/src/request/inside/joins.rs`](../../../../../../crates/core/src/request/inside/joins.rs)

## What it does

> The lines of an open folder that become one line to or from the folder
> (33i): the ones of a box that uses many rows, or that many rows use, and
> the ones of a file with the routes of many files.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/request/inside/joins.rs:7`](../../../../../../crates/core/src/request/inside/joins.rs#L7)
- [module `ikarita-core::request::inside::files`](files.md) · approximate · `use` line · [`crates/core/src/request/inside/joins.rs:9`](../../../../../../crates/core/src/request/inside/joins.rs#L9)
- [module `ikarita-core::request::inside::lines`](lines.md) · approximate · `use` line · [`crates/core/src/request/inside/joins.rs:10`](../../../../../../crates/core/src/request/inside/joins.rs#L10)
- [module `ikarita-core::request::inside::words`](words.md) · approximate · `use` line · [`crates/core/src/request/inside/joins.rs:11`](../../../../../../crates/core/src/request/inside/joins.rs#L11)

Indirect: 21 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__request__inside__files["module files"]
  crate__ikarita_core__request__inside__joins["module joins"]:::this
  crate__ikarita_core__request__inside__lines["module lines"]
  crate__ikarita_core__request__inside__words["module words"]
  crate__ikarita_core__request__inside__joins -.-> crate__ikarita_model
  crate__ikarita_core__request__inside__joins -.-> crate__ikarita_core__request__inside__files
  crate__ikarita_core__request__inside__joins -.-> crate__ikarita_core__request__inside__lines
  crate__ikarita_core__request__inside__joins -.-> crate__ikarita_core__request__inside__words
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
