---
type: Part
title: "module ikarita-core::request::folders"
description: "The frame of a folder that is its own routes: each folder and file in it as in the tree, with the URL that it answers beside its name."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::request`](../request.md) › module `ikarita-core::request::folders`

# module `ikarita-core::request::folders`

- Kind: module
- Code: [`crates/core/src/request/folders.rs`](../../../../../crates/core/src/request/folders.rs)

## What it does

> The frame of a folder that is its own routes: each folder and file in it as in the tree, with the URL that it answers beside its name.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/request/folders.rs:5`](../../../../../crates/core/src/request/folders.rs#L5)
- [module `ikarita-core::levels`](../levels.md) · approximate · `use` line · [`crates/core/src/request/folders.rs:11`](../../../../../crates/core/src/request/folders.rs#L11)
- [module `ikarita-core::request::changed`](changed.md) · approximate · `use` line, path in the code · [`crates/core/src/request/folders.rs:7`](../../../../../crates/core/src/request/folders.rs#L7)
- [module `ikarita-core::request::items`](items.md) · approximate · `use` line · [`crates/core/src/request/folders.rs:8`](../../../../../crates/core/src/request/folders.rs#L8)
- [module `ikarita-core::request::numbers`](numbers.md) · approximate · `use` line · [`crates/core/src/request/folders.rs:9`](../../../../../crates/core/src/request/folders.rs#L9)

Indirect: 20 more parts, through the parts above.

## Used by

- [module `ikarita-core::request::items`](items.md) · approximate · `use` line, path in the code · [`crates/core/src/request/items.rs:12`](../../../../../crates/core/src/request/items.rs#L12)
- [module `ikarita-core::request::level`](level.md) · approximate · `use` line, path in the code · [`crates/core/src/request/level.rs:15`](../../../../../crates/core/src/request/level.rs#L15)

Indirect: 14 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__request__changed["module changed"]
  crate__ikarita_core__request__folders["module folders"]:::this
  crate__ikarita_core__request__items["module items"]
  crate__ikarita_core__request__level["module level"]
  crate__ikarita_core__request__numbers["module numbers"]
  crate__ikarita_core__request__folders -.-> crate__ikarita_model
  crate__ikarita_core__request__folders -.-> crate__ikarita_core__levels
  crate__ikarita_core__request__folders -.-> crate__ikarita_core__request__changed
  crate__ikarita_core__request__folders -.-> crate__ikarita_core__request__items
  crate__ikarita_core__request__folders -.-> crate__ikarita_core__request__numbers
  crate__ikarita_core__request__items -.-> crate__ikarita_core__request__folders
  crate__ikarita_core__request__level -.-> crate__ikarita_core__request__folders
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
