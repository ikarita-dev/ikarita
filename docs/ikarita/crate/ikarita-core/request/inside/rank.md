---
type: Part
title: "module ikarita-core::request::inside::rank"
description: "Orders the rows of a full folder: the rows of the first picture, then URLs, then the files that ask the most, and last the ones with no word."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::inside`](../inside.md) › module `ikarita-core::request::inside::rank`

# module `ikarita-core::request::inside::rank`

- Kind: module
- Code: [`crates/core/src/request/inside/rank.rs`](../../../../../../crates/core/src/request/inside/rank.rs)

## What it does

The description file:

> Orders the rows of a full folder: the rows of the first picture, then URLs, then the files that ask the most, and last the ones with no word.

Written by claude-code/claude-opus-5-6 on 2026-12-28, for commit db30a81. The code changed after this text.

The doc comment:

> Which files of a large folder have a row, and in which order (33i): the
> rows of the first picture, then the files that ask the most.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/request/inside/rank.rs:7`](../../../../../../crates/core/src/request/inside/rank.rs#L7)
- [module `ikarita-core::request::folders`](../folders.md) · approximate · `use` line · [`crates/core/src/request/inside/rank.rs:10`](../../../../../../crates/core/src/request/inside/rank.rs#L10)
- [module `ikarita-core::request::inside::files`](files.md) · approximate · `use` line · [`crates/core/src/request/inside/rank.rs:9`](../../../../../../crates/core/src/request/inside/rank.rs#L9)
- [module `ikarita-core::request::work`](../work.md) · approximate · `use` line · [`crates/core/src/request/inside/rank.rs:11`](../../../../../../crates/core/src/request/inside/rank.rs#L11)

Indirect: 16 more parts, through the parts above.

## Used by

- [module `ikarita-core::request::inside::files`](files.md) · approximate · `use` line, path in the code · [`crates/core/src/request/inside/files.rs:8`](../../../../../../crates/core/src/request/inside/files.rs#L8)

Indirect: 13 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__request__folders["module folders"]:::outside
  crate__ikarita_core__request__inside__files["module files"]
  crate__ikarita_core__request__inside__rank["module rank"]:::this
  crate__ikarita_core__request__work["module work"]:::outside
  crate__ikarita_core__request__inside__files -.-> crate__ikarita_core__request__inside__rank
  crate__ikarita_core__request__inside__rank -.-> crate__ikarita_model
  crate__ikarita_core__request__inside__rank -.-> crate__ikarita_core__request__folders
  crate__ikarita_core__request__inside__rank -.-> crate__ikarita_core__request__inside__files
  crate__ikarita_core__request__inside__rank -.-> crate__ikarita_core__request__work
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
