---
type: Part
title: "module ikarita-core::pages::names"
description: "The path of the page of each part (09a, \"The file of each part\", D150): the encoding `E` of a name, the encoding `F` of a folder, the path of each role, and the two rules of each segment."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::pages`](../pages.md) › module `ikarita-core::pages::names`

# module `ikarita-core::pages::names`

- Kind: module
- Code: [`crates/core/src/pages/names.rs`](../../../../../crates/core/src/pages/names.rs)

## What it does

> The path of the page of each part (09a, "The file of each part", D150):
> the encoding `E` of a name, the encoding `F` of a folder, the path of
> each role, and the two rules of each segment.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/pages/names.rs:8`](../../../../../crates/core/src/pages/names.rs#L8)
- [module `ikarita-core::addresses`](../addresses.md) · approximate · path in the code · [`crates/core/src/pages/names.rs:212`](../../../../../crates/core/src/pages/names.rs#L212)
- [module `ikarita-core::hash`](../hash.md) · approximate · `use` line · [`crates/core/src/pages/names.rs:10`](../../../../../crates/core/src/pages/names.rs#L10)
- [module `ikarita-core::services`](../services.md) · approximate · path in the code · [`crates/core/src/pages/names.rs:212`](../../../../../crates/core/src/pages/names.rs#L212)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__addresses["module addresses"]:::outside
  crate__ikarita_core__hash["module hash"]:::outside
  crate__ikarita_core__pages__names["module names"]:::this
  crate__ikarita_core__services["module services"]:::outside
  crate__ikarita_core__pages__names -.-> crate__ikarita_model
  crate__ikarita_core__pages__names -.-> crate__ikarita_core__addresses
  crate__ikarita_core__pages__names -.-> crate__ikarita_core__hash
  crate__ikarita_core__pages__names -.-> crate__ikarita_core__services
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
