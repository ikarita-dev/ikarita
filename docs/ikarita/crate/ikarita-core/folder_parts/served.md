---
type: Part
title: "module ikarita-core::folder_parts::served"
description: "The static folder of a Go or Rust program and of a Worker (28a, \"The second release\"): one part inside the App that serves it, when the folder is in the repository, holds no code and is not a website of its own (D715)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::folder_parts`](../folder_parts.md) › module `ikarita-core::folder_parts::served`

# module `ikarita-core::folder_parts::served`

- Kind: module
- Code: [`crates/core/src/folder_parts/served.rs`](../../../../../crates/core/src/folder_parts/served.rs)

## What it does

> The static folder of a Go or Rust program and of a Worker (28a, "The second release"): one part inside the App that serves it, when the folder is in the repository, holds no code and is not a website of its own (D715).
>
> A reader gives only the folder that the code or the Wrangler file names:
> whether a website of another reader is there depends on all the parts.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/core/src/folder_parts/served.rs:10`](../../../../../crates/core/src/folder_parts/served.rs#L10)
- [module `ikarita-core::folder_parts::held`](held.md) · approximate · path in the code · [`crates/core/src/folder_parts/served.rs:34`](../../../../../crates/core/src/folder_parts/served.rs#L34)
- [module `ikarita-core::hosted`](../hosted.md) · approximate · `use` line · [`crates/core/src/folder_parts/served.rs:14`](../../../../../crates/core/src/folder_parts/served.rs#L14)
- [module `ikarita-core::run`](../run.md) · approximate · `use` line · [`crates/core/src/folder_parts/served.rs:15`](../../../../../crates/core/src/folder_parts/served.rs#L15)
- [module `ikarita-core::served`](../served.md) · approximate · `use` line, path in the code · [`crates/core/src/folder_parts/served.rs:16`](../../../../../crates/core/src/folder_parts/served.rs#L16)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__folder_Uparts__held["module held"]
  crate__ikarita_core__folder_Uparts__served["module served"]:::this
  crate__ikarita_core__hosted["module hosted"]:::outside
  crate__ikarita_core__run["module run"]:::outside
  crate__ikarita_core__served["module served"]:::outside
  crate__ikarita_core__folder_Uparts__served -.-> crate__ikarita_model
  crate__ikarita_core__folder_Uparts__served -.-> crate__ikarita_core__folder_Uparts__held
  crate__ikarita_core__folder_Uparts__served -.-> crate__ikarita_core__hosted
  crate__ikarita_core__folder_Uparts__served -.-> crate__ikarita_core__run
  crate__ikarita_core__folder_Uparts__served -.-> crate__ikarita_core__served
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
