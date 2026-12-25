---
type: Part
title: "module ikarita-core::files"
description: "The files of each part (07a, \"The files\"; 02b, \"The files of a part\"; D126): the files that are never owned, the own files, the other files by the deepest folder, and the order."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::files`

# module `ikarita-core::files`

- Kind: module
- Code: [`crates/core/src/files.rs`](../../../../crates/core/src/files.rs)

## What it does

> The files of each part (07a, "The files"; 02b, "The files of a part";
> D126): the files that are never owned, the own files, the other files
> by the deepest folder, and the order.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/files.rs:7`](../../../../crates/core/src/files.rs#L7)
- [module `ikarita-core::folder_parts`](folder_parts.md) · approximate · `use` line · [`crates/core/src/files.rs:9`](../../../../crates/core/src/files.rs#L9)

Indirect: 28 more parts, through the parts above.

## Used by

- [module `ikarita-core::build`](build.md) · approximate · `use` line · [`crates/core/src/build.rs:16`](../../../../crates/core/src/build.rs#L16)

Indirect: 23 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__build["module build"]
  crate__ikarita_core__files["module files"]:::this
  crate__ikarita_core__folder_Uparts["module folder_parts"]
  crate__ikarita_core__build -.-> crate__ikarita_core__files
  crate__ikarita_core__files -.-> crate__ikarita_model
  crate__ikarita_core__files -.-> crate__ikarita_core__folder_Uparts
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
