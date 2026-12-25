---
type: Part
title: "module ikarita-core::folder_parts::held"
description: "The static folder of a program that names its files one by one (28a, D717): `include_bytes!(\"../assets/static/app.js\")`, often in a file that a build writes."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::folder_parts`](../folder_parts.md) › module `ikarita-core::folder_parts::held`

# module `ikarita-core::folder_parts::held`

- Kind: module
- Code: [`crates/core/src/folder_parts/held.rs`](../../../../../crates/core/src/folder_parts/held.rs)

## What it does

> The static folder of a program that names its files one by one (28a, D717): `include_bytes!("../assets/static/app.js")`, often in a file that a build writes. Only a browser reads a script or a style, so the folder is for the browser.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/folder_parts/held.rs:5`](../../../../../crates/core/src/folder_parts/held.rs#L5)
- [module `ikarita-core::run`](../run.md) · approximate · `use` line · [`crates/core/src/folder_parts/held.rs:8`](../../../../../crates/core/src/folder_parts/held.rs#L8)
- [module `ikarita-core::served`](../served.md) · approximate · `use` line · [`crates/core/src/folder_parts/held.rs:9`](../../../../../crates/core/src/folder_parts/held.rs#L9)

## Used by

- [module `ikarita-core::folder_parts::served`](served.md) · approximate · path in the code · [`crates/core/src/folder_parts/served.rs:34`](../../../../../crates/core/src/folder_parts/served.rs#L34)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__folder_Uparts__held["module held"]:::this
  crate__ikarita_core__folder_Uparts__served["module served"]
  crate__ikarita_core__run["module run"]:::outside
  crate__ikarita_core__served["module served"]:::outside
  crate__ikarita_core__folder_Uparts__held -.-> crate__ikarita_model
  crate__ikarita_core__folder_Uparts__held -.-> crate__ikarita_core__run
  crate__ikarita_core__folder_Uparts__held -.-> crate__ikarita_core__served
  crate__ikarita_core__folder_Uparts__served -.-> crate__ikarita_core__folder_Uparts__held
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
