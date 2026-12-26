---
type: Part
title: "module ikarita-core::request::numbers"
description: "The numbers on the boxes of a request (33a, \"The three sizes of an item\"): each one comes from the map data."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::request`](../request.md) › module `ikarita-core::request::numbers`

# module `ikarita-core::request::numbers`

- Kind: module
- Code: [`crates/core/src/request/numbers.rs`](../../../../../crates/core/src/request/numbers.rs)

## What it does

> The numbers on the boxes of a request (33a, "The three sizes of an
> item"): each one comes from the map data.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/request/numbers.rs:6`](../../../../../crates/core/src/request/numbers.rs#L6)
- [module `ikarita-core::request::data`](data.md) · approximate · path in the code · [`crates/core/src/request/numbers.rs:103`](../../../../../crates/core/src/request/numbers.rs#L103)
- [module `ikarita-core::request::urls`](urls.md) · approximate · `use` line · [`crates/core/src/request/numbers.rs:8`](../../../../../crates/core/src/request/numbers.rs#L8)

Indirect: 24 more parts, through the parts above.

## Used by

- [module `ikarita-core::request::data`](data.md) · approximate · path in the code · [`crates/core/src/request/data.rs:154`](../../../../../crates/core/src/request/data.rs#L154)
- [module `ikarita-core::request::folders`](folders.md) · approximate · `use` line · [`crates/core/src/request/folders.rs:9`](../../../../../crates/core/src/request/folders.rs#L9)
- [module `ikarita-core::request::head`](head.md) · approximate · `use` line · [`crates/core/src/request/head.rs:8`](../../../../../crates/core/src/request/head.rs#L8)
- [module `ikarita-core::request::items`](items.md) · approximate · `use` line · [`crates/core/src/request/items.rs:11`](../../../../../crates/core/src/request/items.rs#L11)
- [module `ikarita-core::request::work`](work.md) · approximate · 1 relation of a part inside · [`crates/core/src/request/work/words.rs:5`](../../../../../crates/core/src/request/work/words.rs#L5)

Indirect: 12 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__request__data["module data"]
  crate__ikarita_core__request__folders["module folders"]
  crate__ikarita_core__request__head["module head"]
  crate__ikarita_core__request__items["module items"]
  crate__ikarita_core__request__numbers["module numbers"]:::this
  crate__ikarita_core__request__urls["module urls"]
  crate__ikarita_core__request__work["module work"]
  crate__ikarita_core__request__data -.-> crate__ikarita_core__request__numbers
  crate__ikarita_core__request__folders -.-> crate__ikarita_core__request__numbers
  crate__ikarita_core__request__head -.-> crate__ikarita_core__request__numbers
  crate__ikarita_core__request__items -.-> crate__ikarita_core__request__numbers
  crate__ikarita_core__request__numbers -.-> crate__ikarita_model
  crate__ikarita_core__request__numbers -.-> crate__ikarita_core__request__data
  crate__ikarita_core__request__numbers -.-> crate__ikarita_core__request__urls
  crate__ikarita_core__request__work -.-> crate__ikarita_core__request__numbers
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
