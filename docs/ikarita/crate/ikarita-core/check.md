---
type: Part
title: "module ikarita-core::check"
description: "The check of the facts of each reader (03a, \"The core checks the facts\"; 07a)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::check`

# module `ikarita-core::check`

- Kind: module
- Code: [`crates/core/src/check.rs`](../../../../crates/core/src/check.rs)

## What it does

> The check of the facts of each reader (03a, "The core checks the
> facts"; 07a). A failure is a defect of the reader: the tool stops with
> an internal error that names the reader.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/check.rs:8`](../../../../crates/core/src/check.rs#L8)
- [module `ikarita-core::error`](error.md) · approximate · `use` line · [`crates/core/src/check.rs:11`](../../../../crates/core/src/check.rs#L11)
- [module `ikarita-core::folder_parts`](folder_parts.md) · approximate · `use` line · [`crates/core/src/check.rs:12`](../../../../crates/core/src/check.rs#L12)
- [module `ikarita-core::run`](run.md) · approximate · `use` line · [`crates/core/src/check.rs:13`](../../../../crates/core/src/check.rs#L13)

Indirect: 23 more parts, through the parts above.

## Used by

- [module `ikarita-core::build`](build.md) · approximate · `use` line · [`crates/core/src/build.rs:12`](../../../../crates/core/src/build.rs#L12)

Indirect: 22 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__build["module build"]
  crate__ikarita_core__check["module check"]:::this
  crate__ikarita_core__error["module error"]
  crate__ikarita_core__folder_Uparts["module folder_parts"]
  crate__ikarita_core__run["module run"]
  crate__ikarita_core__build -.-> crate__ikarita_core__check
  crate__ikarita_core__check -.-> crate__ikarita_model
  crate__ikarita_core__check -.-> crate__ikarita_core__error
  crate__ikarita_core__check -.-> crate__ikarita_core__folder_Uparts
  crate__ikarita_core__check -.-> crate__ikarita_core__run
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
