---
type: Part
title: "module ikarita-core::request::work::files"
description: "Which files of a closed folder have a row, and in which order: facts of the code only, never the name of a file."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::work`](../work.md) › module `ikarita-core::request::work::files`

# module `ikarita-core::request::work::files`

- Kind: module
- Code: [`crates/core/src/request/work/files.rs`](../../../../../../crates/core/src/request/work/files.rs)

## What it does

> Which files of a closed folder have a row, and in which order: facts of the code only, never the name of a file.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/request/work/files.rs:6`](../../../../../../crates/core/src/request/work/files.rs#L6)
- [module `ikarita-core::levels`](../../levels.md) · approximate · `use` line · [`crates/core/src/request/work/files.rs:9`](../../../../../../crates/core/src/request/work/files.rs#L9)
- [module `ikarita-core::request::changed`](../changed.md) · approximate · `use` line, path in the code · [`crates/core/src/request/work/files.rs:10`](../../../../../../crates/core/src/request/work/files.rs#L10)
- [module `ikarita-core::request::work::words`](words.md) · approximate · `use` line, path in the code · [`crates/core/src/request/work/files.rs:8`](../../../../../../crates/core/src/request/work/files.rs#L8)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `ikarita-core::request::work::words`](words.md) · approximate · `use` line · [`crates/core/src/request/work/words.rs:3`](../../../../../../crates/core/src/request/work/words.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__request__changed["module changed"]:::outside
  crate__ikarita_core__request__work__files["module files"]:::this
  crate__ikarita_core__request__work__words["module words"]
  crate__ikarita_core__request__work__files -.-> crate__ikarita_model
  crate__ikarita_core__request__work__files -.-> crate__ikarita_core__levels
  crate__ikarita_core__request__work__files -.-> crate__ikarita_core__request__changed
  crate__ikarita_core__request__work__files -.-> crate__ikarita_core__request__work__words
  crate__ikarita_core__request__work__words -.-> crate__ikarita_core__request__work__files
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
